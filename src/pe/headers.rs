//! PE structure types: DOS header, COFF header, optional header (PE32/PE32+).

#![deny(clippy::arithmetic_side_effects)]

use crate::pe::error::ParseError;
use crate::pe::reader::Reader;

/// Offset of `e_lfanew` inside the DOS header.
pub const LFANEW_OFFSET: usize = 0x3C;
/// Size of the DOS header as parsed here (we only read the fields we need).
#[allow(dead_code)]
pub const DOS_HEADER_MIN_SIZE: usize = 0x40;

pub const PE_SIGNATURE: [u8; 4] = *b"PE\0\0";
pub const DOS_MAGIC: [u8; 2] = *b"MZ";

pub const OPT_MAGIC_PE32: u16 = 0x10B;
pub const OPT_MAGIC_PE32_PLUS: u16 = 0x20B;

/// Maximum number of data directories we will accept (spec allows any, but
/// real files have 16; larger values are a common malformation trick).
pub const MAX_DATA_DIRECTORIES: u32 = 16;
/// Sanity cap on section count (spec limit is 96 for PE32+).
pub const MAX_SECTIONS: u16 = 96;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DosHeader {
    pub magic: [u8; 2],
    pub lfanew: u32,
}

impl DosHeader {
    pub fn parse(buf: &[u8]) -> Result<Self, ParseError> {
        let mut r = Reader::with_position(buf, 0)?;
        let magic_bytes = r.read_bytes(2)?;
        let magic = [magic_bytes[0], magic_bytes[1]];
        if magic != DOS_MAGIC {
            return Err(ParseError::BadDosMagic {
                expected: DOS_MAGIC,
                got: magic,
            });
        }
        // Skip to e_lfanew (offset 0x3C) using a checked seek.
        let raw = r.slice_at(LFANEW_OFFSET, 4)?;
        let lfanew = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
        Ok(Self { magic, lfanew })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoffHeader {
    pub machine: u16,
    pub number_of_sections: u16,
    pub time_date_stamp: u32,
    pub pointer_to_symbol_table: u32,
    pub number_of_symbols: u32,
    pub size_of_optional_header: u16,
    pub characteristics: u16,
}

impl CoffHeader {
    pub fn parse(r: &mut Reader<'_>) -> Result<Self, ParseError> {
        Ok(Self {
            machine: r.read_u16()?,
            number_of_sections: r.read_u16()?,
            time_date_stamp: r.read_u32()?,
            pointer_to_symbol_table: r.read_u32()?,
            number_of_symbols: r.read_u32()?,
            size_of_optional_header: r.read_u16()?,
            characteristics: r.read_u16()?,
        })
    }

    pub fn machine_name(&self) -> &'static str {
        match self.machine {
            0x014C => "i386",
            0x8664 => "x86-64",
            0xAA64 => "ARM64",
            0x01C4 => "ARM",
            0x0200 => "IA64",
            _ => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDirectory {
    pub virtual_address: u32,
    pub size: u32,
}

impl DataDirectory {
    pub fn is_present(&self) -> bool {
        self.virtual_address != 0 && self.size != 0
    }
}

/// Well-known data directory indices.
#[allow(dead_code)]
pub mod dir {
    pub const EXPORT: usize = 0;
    pub const IMPORT: usize = 1;
    pub const RESOURCE: usize = 2;
    pub const EXCEPTION: usize = 3;
    pub const SECURITY: usize = 4;
    pub const BASERELOC: usize = 5;
    pub const DEBUG: usize = 6;
    pub const ARCHITECTURE: usize = 7;
    pub const GLOBALPTR: usize = 8;
    pub const TLS: usize = 9;
    pub const LOAD_CONFIG: usize = 10;
    pub const BOUND_IMPORT: usize = 11;
    pub const IAT: usize = 12;
    pub const DELAY_IMPORT: usize = 13;
    pub const CLR_RUNTIME: usize = 14;
    pub const RESERVED: usize = 15;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionalHeader {
    pub magic: u16,
    pub major_linker_version: u8,
    pub minor_linker_version: u8,
    pub size_of_code: u32,
    pub size_of_initialized_data: u32,
    pub size_of_uninitialized_data: u32,
    pub address_of_entry_point: u32,
    pub base_of_code: u32,
    /// PE32 only.
    pub base_of_data: Option<u32>,
    pub image_base: u64,
    pub section_alignment: u32,
    pub file_alignment: u32,
    pub major_os_version: u16,
    pub minor_os_version: u16,
    pub major_image_version: u16,
    pub minor_image_version: u16,
    pub major_subsystem_version: u16,
    pub minor_subsystem_version: u16,
    pub size_of_image: u32,
    pub size_of_headers: u32,
    pub check_sum: u32,
    pub subsystem: u16,
    pub dll_characteristics: u16,
    pub size_of_stack_reserve: u64,
    pub size_of_stack_commit: u64,
    pub size_of_heap_reserve: u64,
    pub size_of_heap_commit: u64,
    pub loader_flags: u32,
    pub number_of_rva_and_sizes: u32,
    pub data_directories: Vec<DataDirectory>,
}

impl OptionalHeader {
    pub fn parse(r: &mut Reader<'_>) -> Result<Self, ParseError> {
        let magic = r.read_u16()?;
        if magic != OPT_MAGIC_PE32 && magic != OPT_MAGIC_PE32_PLUS {
            return Err(ParseError::BadOptionalMagic { magic });
        }
        let is_pe32_plus = magic == OPT_MAGIC_PE32_PLUS;

        let major_linker_version = r.read_u8()?;
        let minor_linker_version = r.read_u8()?;
        let size_of_code = r.read_u32()?;
        let size_of_initialized_data = r.read_u32()?;
        let size_of_uninitialized_data = r.read_u32()?;
        let address_of_entry_point = r.read_u32()?;
        let base_of_code = r.read_u32()?;

        let base_of_data = if is_pe32_plus {
            None
        } else {
            Some(r.read_u32()?)
        };

        let image_base = if is_pe32_plus {
            r.read_u64()?
        } else {
            u64::from(r.read_u32()?)
        };

        let section_alignment = r.read_u32()?;
        let file_alignment = r.read_u32()?;
        let major_os_version = r.read_u16()?;
        let minor_os_version = r.read_u16()?;
        let major_image_version = r.read_u16()?;
        let minor_image_version = r.read_u16()?;
        let major_subsystem_version = r.read_u16()?;
        let minor_subsystem_version = r.read_u16()?;
        let _win32_version_value = r.read_u32()?;
        let size_of_image = r.read_u32()?;
        let size_of_headers = r.read_u32()?;
        let check_sum = r.read_u32()?;
        let subsystem = r.read_u16()?;
        let dll_characteristics = r.read_u16()?;

        let (size_of_stack_reserve, size_of_stack_commit, size_of_heap_reserve, size_of_heap_commit) =
            if is_pe32_plus {
                (r.read_u64()?, r.read_u64()?, r.read_u64()?, r.read_u64()?)
            } else {
                (
                    u64::from(r.read_u32()?),
                    u64::from(r.read_u32()?),
                    u64::from(r.read_u32()?),
                    u64::from(r.read_u32()?),
                )
            };

        let loader_flags = r.read_u32()?;
        let number_of_rva_and_sizes = r.read_u32()?;

        // Malformation guard: never trust the declared directory count.
        let declared = number_of_rva_and_sizes;
        let count = declared.min(MAX_DATA_DIRECTORIES) as usize;
        let mut data_directories = Vec::with_capacity(count);
        for _ in 0..count {
            let va = r.read_u32()?;
            let size = r.read_u32()?;
            data_directories.push(DataDirectory {
                virtual_address: va,
                size,
            });
        }

        Ok(Self {
            magic,
            major_linker_version,
            minor_linker_version,
            size_of_code,
            size_of_initialized_data,
            size_of_uninitialized_data,
            address_of_entry_point,
            base_of_code,
            base_of_data,
            image_base,
            section_alignment,
            file_alignment,
            major_os_version,
            minor_os_version,
            major_image_version,
            minor_image_version,
            major_subsystem_version,
            minor_subsystem_version,
            size_of_image,
            size_of_headers,
            check_sum,
            subsystem,
            dll_characteristics,
            size_of_stack_reserve,
            size_of_stack_commit,
            size_of_heap_reserve,
            size_of_heap_commit,
            loader_flags,
            number_of_rva_and_sizes,
            data_directories,
        })
    }

    pub fn is_pe32_plus(&self) -> bool {
        self.magic == OPT_MAGIC_PE32_PLUS
    }

    pub fn directory(&self, index: usize) -> Option<&DataDirectory> {
        self.data_directories.get(index)
    }

    pub fn subsystem_name(&self) -> &'static str {
        match self.subsystem {
            1 => "native",
            2 => "windows_gui",
            3 => "windows_cui",
            5 => "os2_cui",
            7 => "posix_cui",
            9 => "windows_ce_gui",
            10 => "efi_application",
            16 => "windows_boot_application",
            _ => "unknown",
        }
    }
}
