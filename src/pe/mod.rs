//! Top-level PE file parsing: DOS → signature → COFF → optional header →
//! section table, followed by structural validation.

#![deny(clippy::arithmetic_side_effects)]

pub mod error;
pub mod headers;
pub mod reader;
pub mod sections;
pub mod validate;

use crate::pe::error::ParseError;
use crate::pe::headers::{
    CoffHeader, DataDirectory, DosHeader, OptionalHeader, PE_SIGNATURE,
};
use crate::pe::reader::Reader;
use crate::pe::sections::{parse_sections, section_table_offset, Section};

/// A parsed PE image (PE32 or PE32+).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeFile {
    pub dos: DosHeader,
    pub coff: CoffHeader,
    pub optional: OptionalHeader,
    pub sections: Vec<Section>,
    pub size: usize,
}

impl PeFile {
    /// Parse a PE image from raw bytes. Never panics: every failure is a
    /// [`ParseError`].
    pub fn parse(buf: &[u8]) -> Result<Self, ParseError> {
        let size = buf.len();

        // DOS header.
        let dos = DosHeader::parse(buf)?;
        let lfanew = dos.lfanew as usize;
        if lfanew >= size {
            return Err(ParseError::LfanewOutOfBounds {
                offset: dos.lfanew,
                size,
            });
        }

        // PE signature.
        let sig = Reader::with_position(buf, lfanew)?;
        let got = sig.slice_at(lfanew, 4)?;
        if got != PE_SIGNATURE {
            return Err(ParseError::BadPeSignature {
                expected: PE_SIGNATURE,
                got: [got[0], got[1], got[2], got[3]],
            });
        }

        // COFF header starts right after the 4-byte signature.
        let mut r = Reader::with_position(buf, lfanew.checked_add(4).ok_or(
            ParseError::RangeOverflow {
                offset: lfanew,
                size: 4,
            },
        )?)?;
        let coff = CoffHeader::parse(&mut r)?;

        // Optional header: bounded by the COFF-declared size so a bogus
        // `size_of_optional_header` cannot run us off into other data.
        let opt_start = r.position();
        let opt_len = coff.size_of_optional_header as usize;
        let opt_slice = r.slice_at(opt_start, opt_len)?;
        let mut opt_reader = Reader::new(opt_slice);
        let optional = OptionalHeader::parse(&mut opt_reader)?;

        // Section table immediately follows the optional header.
        let table_off = section_table_offset(lfanew, &coff).ok_or(ParseError::RangeOverflow {
            offset: lfanew,
            size: coff.size_of_optional_header as usize,
        })?;
        let sections = parse_sections(buf, table_off, &coff)?;

        let pe = Self {
            dos,
            coff,
            optional,
            sections,
            size,
        };
        validate::check_structure(&pe, buf)?;
        Ok(pe)
    }

    pub fn is_pe32_plus(&self) -> bool {
        self.optional.is_pe32_plus()
    }

    pub fn directory(&self, index: usize) -> Option<&DataDirectory> {
        self.optional.directory(index)
    }

    /// Version string, e.g. "PE32+".
    pub fn format_name(&self) -> &'static str {
        if self.is_pe32_plus() {
            "PE32+"
        } else {
            "PE32"
        }
    }
}
