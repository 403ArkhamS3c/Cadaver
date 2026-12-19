//! Section table parsing and RVA → file offset mapping.

#![deny(clippy::arithmetic_side_effects)]

use crate::pe::error::ParseError;
use crate::pe::headers::{CoffHeader, OptionalHeader, MAX_SECTIONS};
use crate::pe::reader::{checked_range, Reader};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub virtual_size: u32,
    pub virtual_address: u32,
    pub size_of_raw_data: u32,
    pub pointer_to_raw_data: u32,
    pub pointer_to_relocations: u32,
    pub pointer_to_linenumbers: u32,
    pub number_of_relocations: u16,
    pub number_of_linenumbers: u16,
    pub characteristics: u32,
}

impl Section {
    /// Section flags decoded from `characteristics`.
    pub fn flags(&self) -> SectionFlags {
        SectionFlags(self.characteristics)
    }

    /// Virtual extent of the section: `max(virtual_size, size_of_raw_data)`
    /// rounded considerations are left to validation; this is the raw value.
    pub fn virtual_end(&self) -> Option<u32> {
        self.virtual_address
            .checked_add(self.virtual_size.max(self.size_of_raw_data))
    }

    /// File range covered by the section's raw data, if it has any.
    pub fn raw_range(&self) -> Option<(usize, usize)> {
        if self.size_of_raw_data == 0 || self.pointer_to_raw_data == 0 {
            return None;
        }
        Some((
            self.pointer_to_raw_data as usize,
            self.size_of_raw_data as usize,
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionFlags(pub u32);

impl SectionFlags {
    pub const CODE: u32 = 0x0000_0020;
    pub const INITIALIZED_DATA: u32 = 0x0000_0040;
    pub const UNINITIALIZED_DATA: u32 = 0x0000_0080;
    pub const LINK_INFO: u32 = 0x0000_0200;
    pub const LINK_REMOVE: u32 = 0x0000_0800;
    pub const LINK_COMDAT: u32 = 0x0000_1000;
    pub const GPREL: u32 = 0x0000_8000;
    pub const LNK_NRELOC_OVFL: u32 = 0x0100_0000;
    pub const MEM_DISCARDABLE: u32 = 0x0200_0000;
    pub const MEM_NOT_CACHED: u32 = 0x0400_0000;
    pub const MEM_NOT_PAGED: u32 = 0x0800_0000;
    pub const MEM_SHARED: u32 = 0x1000_0000;
    pub const MEM_EXECUTE: u32 = 0x2000_0000;
    pub const MEM_READ: u32 = 0x4000_0000;
    pub const MEM_WRITE: u32 = 0x8000_0000;

    pub fn contains(self, flag: u32) -> bool {
        self.0 & flag != 0
    }

    pub fn is_executable(&self) -> bool {
        self.contains(Self::MEM_EXECUTE)
    }

    pub fn is_writable(&self) -> bool {
        self.contains(Self::MEM_WRITE)
    }

    pub fn is_readable(&self) -> bool {
        self.contains(Self::MEM_READ)
    }

    /// Section name per characteristics (used by anomaly detection).
    pub fn permissions(&self) -> String {
        let mut parts = Vec::new();
        parts.push(if self.is_readable() { "r" } else { "-" });
        parts.push(if self.contains(Self::MEM_WRITE) {
            "w"
        } else {
            "-"
        });
        parts.push(if self.is_executable() { "x" } else { "-" });
        parts.concat()
    }
}

pub fn parse_sections(
    buf: &[u8],
    table_offset: usize,
    coff: &CoffHeader,
) -> Result<Vec<Section>, ParseError> {
    if coff.number_of_sections > MAX_SECTIONS {
        return Err(ParseError::ImplausibleSectionCount {
            count: coff.number_of_sections,
            max: MAX_SECTIONS,
        });
    }

    let count = coff.number_of_sections as usize;
    let mut sections = Vec::with_capacity(count);
    let mut r = Reader::with_position(buf, table_offset)?;

    for index in 0..count {
        // Each header is 40 bytes; validate the whole header is inside the
        // file before reading any field from it.
        let header_start = r.position();
        checked_range(buf.len(), header_start, 40).ok_or(ParseError::SectionHeaderOutOfBounds {
            index,
            offset: header_start,
        })?;

        let name = r.read_fixed_ascii(8).map_err(|_| ParseError::BadSectionName { index })?;
        let s = Section {
            name,
            virtual_size: r.read_u32()?,
            virtual_address: r.read_u32()?,
            size_of_raw_data: r.read_u32()?,
            pointer_to_raw_data: r.read_u32()?,
            pointer_to_relocations: r.read_u32()?,
            pointer_to_linenumbers: r.read_u32()?,
            number_of_relocations: r.read_u16()?,
            number_of_linenumbers: r.read_u16()?,
            characteristics: r.read_u32()?,
        };
        sections.push(s);
    }

    Ok(sections)
}

/// Map an RVA to a file offset using the section table.
///
/// Returns `None` if the RVA falls outside every section (or points into a
/// section with no raw data). Overflow in the arithmetic is impossible to
/// ignore: all additions use `checked_add`.
pub fn rva_to_offset(sections: &[Section], rva: u32) -> Option<usize> {
    let rva = rva as usize;
    for s in sections {
        let start = s.virtual_address as usize;
        // Extent covers at least raw data; virtual_size may be smaller.
        let extent = (s.virtual_size.max(s.size_of_raw_data)) as usize;
        let end = start.checked_add(extent)?;
        if rva >= start && rva < end {
            let delta = rva.checked_sub(start)?;
            let raw_off = s.pointer_to_raw_data as usize;
            let offset = raw_off.checked_add(delta)?;
            // The mapped byte must lie inside the section's raw data.
            if delta < s.size_of_raw_data as usize {
                return Some(offset);
            }
            return None;
        }
    }
    None
}

/// Map an RVA and a size to a validated file byte range.
#[allow(dead_code)]
pub fn rva_range(
    sections: &[Section],
    buf_len: usize,
    rva: u32,
    size: usize,
) -> Option<(usize, usize)> {
    let offset = rva_to_offset(sections, rva)?;
    checked_range(buf_len, offset, size)
}

/// Validate that a section's raw data range lies inside the file.
pub fn section_raw_in_bounds(buf_len: usize, s: &Section) -> bool {
    match s.raw_range() {
        None => true,
        Some((off, size)) => checked_range(buf_len, off, size).is_some(),
    }
}

/// Convenience: locate the section table offset right after the optional header.
pub fn section_table_offset(lfanew: usize, coff: &CoffHeader) -> Option<usize> {
    // PE sig (4) + COFF (20) + optional header size.
    let base = lfanew
        .checked_add(4)?
        .checked_add(20)?
        .checked_add(coff.size_of_optional_header as usize)?;
    Some(base)
}

/// Validate structural relationships reported by [`crate::pe::validate`].
pub fn section_overlaps(a: &Section, b: &Section) -> bool {
    let (Some(a_end), Some(b_end)) = (a.virtual_end(), b.virtual_end()) else {
        return false;
    };
    a.virtual_address < b_end && b.virtual_address < a_end
}

/// True if the optional header's declared alignments are sane.
pub fn alignments_sane(opt: &OptionalHeader) -> bool {
    opt.section_alignment != 0
        && opt.file_alignment != 0
        && opt.section_alignment >= opt.file_alignment
}
