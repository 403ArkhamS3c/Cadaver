//! Structural validation of a parsed PE image (project plan §10).
//!
//! Checks that catch the malformations listed in the threat model:
//! truncated files, implausible headers, overlapping sections, raw data
//! outside the file, and bogus alignments.

#![deny(clippy::arithmetic_side_effects)]

use crate::pe::error::ParseError;
use crate::pe::headers::MAX_DATA_DIRECTORIES;
use crate::pe::sections::{alignments_sane, section_overlaps, section_raw_in_bounds, Section};
use crate::pe::PeFile;

/// A non-fatal structural observation. Fatal problems surface as
/// [`ParseError`]; these feed the anomaly report instead.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Anomaly {
    SectionOverlap { first: String, second: String },
    SectionRawOutOfBounds { section: String },
    RawDataBeyondEof { section: String },
    MissingOrZeroAlignment,
    ImplausibleEntryPoint { entry: u32, image_size: u32 },
    TruncatedSectionData { section: String },
    DeclaredDirectoryCountTooLarge { declared: u32, capped: u32 },
    SectionNotAligned { section: String, address: u32, alignment: u32 },
    EmptySectionTable,
    WritableExecutableSection { section: String },
}

/// Run all fatal checks. Returns `Ok(())` if the structure is coherent
/// enough to continue parsing.
pub fn check_structure(pe: &PeFile, buf: &[u8]) -> Result<(), ParseError> {
    // The optional header must be present (a PE without it is not parseable).
    if pe.coff.size_of_optional_header == 0 {
        return Err(ParseError::InvalidValue {
            field: "size_of_optional_header",
            value: 0,
        });
    }

    // Every section's raw data must lie inside the file. This is the check
    // that makes downstream reads provably in-bounds.
    for (index, s) in pe.sections.iter().enumerate() {
        if !section_raw_in_bounds(buf.len(), s) {
            return Err(ParseError::SectionHeaderOutOfBounds {
                index,
                offset: s.pointer_to_raw_data as usize,
            });
        }
        // Raw data range must not overflow the file either (checked_range
        // already covers this, but keep the failure specific).
        if let Some((off, size)) = s.raw_range() {
            if off.checked_add(size).map_or(true, |end| end > buf.len()) {
                return Err(ParseError::RangeOutOfBounds {
                    offset: off,
                    size,
                    len: buf.len(),
                });
            }
        }
    }

    // The declared section table itself must fit in the file.
    let table_end = pe
        .sections
        .last()
        .map(|_| pe.sections.len())
        .unwrap_or(0)
        .checked_mul(40)
        .and_then(|bytes| {
            let start = crate::pe::sections::section_table_offset(
                pe.dos.lfanew as usize,
                &pe.coff,
            )?;
            start.checked_add(bytes)
        });
    if let Some(end) = table_end {
        if end > buf.len() {
            return Err(ParseError::RangeOutOfBounds {
                offset: end.saturating_sub(40),
                size: 40,
                len: buf.len(),
            });
        }
    }

    Ok(())
}

/// Collect non-fatal anomalies for reporting.
pub fn collect_anomalies(pe: &PeFile, buf: &[u8]) -> Vec<Anomaly> {
    let mut out = Vec::new();

    // Overlapping virtual ranges.
    for i in 0..pe.sections.len() {
        for j in i.saturating_add(1)..pe.sections.len() {
            if section_overlaps(&pe.sections[i], &pe.sections[j]) {
                out.push(Anomaly::SectionOverlap {
                    first: pe.sections[i].name.clone(),
                    second: pe.sections[j].name.clone(),
                });
            }
        }
    }

    // Raw data beyond EOF / truncation.
    for s in &pe.sections {
        if let Some((off, size)) = s.raw_range() {
            match off.checked_add(size) {
                Some(end) if end > buf.len() => {
                    out.push(Anomaly::RawDataBeyondEof {
                        section: s.name.clone(),
                    });
                }
                Some(_) => {}
                None => {
                    out.push(Anomaly::SectionRawOutOfBounds {
                        section: s.name.clone(),
                    });
                }
            }
        }
    }

    // Alignment sanity.
    if !alignments_sane(&pe.optional) {
        out.push(Anomaly::MissingOrZeroAlignment);
    } else {
        let fa = pe.optional.file_alignment;
        for s in &pe.sections {
            if s.pointer_to_raw_data != 0
                && s.pointer_to_raw_data.checked_rem(fa) != Some(0)
            {
                out.push(Anomaly::SectionNotAligned {
                    section: s.name.clone(),
                    address: s.pointer_to_raw_data,
                    alignment: fa,
                });
            }
        }
    }

    // Entry point inside the image?
    if pe.optional.address_of_entry_point != 0
        && pe.optional.address_of_entry_point >= pe.optional.size_of_image
    {
        out.push(Anomaly::ImplausibleEntryPoint {
            entry: pe.optional.address_of_entry_point,
            image_size: pe.optional.size_of_image,
        });
    }

    // Declared directory count beyond spec (parser caps it at 16).
    if pe.optional.number_of_rva_and_sizes > MAX_DATA_DIRECTORIES {
        out.push(Anomaly::DeclaredDirectoryCountTooLarge {
            declared: pe.optional.number_of_rva_and_sizes,
            capped: MAX_DATA_DIRECTORIES,
        });
    }

    if pe.sections.is_empty() {
        out.push(Anomaly::EmptySectionTable);
    }

    // W+X sections are suspicious (packers/reflective loaders love them).
    for s in &pe.sections {
        let f = s.flags();
        if f.is_writable() && f.is_executable() {
            out.push(Anomaly::WritableExecutableSection {
                section: s.name.clone(),
            });
        }
    }

    out
}

/// Map a section's raw range against the buffer; helper for analysis code.
pub fn section_data<'a>(buf: &'a [u8], s: &Section) -> Option<&'a [u8]> {
    let (off, size) = s.raw_range()?;
    crate::pe::reader::checked_range(buf.len(), off, size).map(|(a, b)| &buf[a..b])
}
