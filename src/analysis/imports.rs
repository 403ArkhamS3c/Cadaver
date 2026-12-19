//! Import table parsing (§5.2 Import Analysis).
//!
//! Reads the import directory (data directory index 1) and extracts imported
//! DLLs and function names. All reads go through the RVA mapper and the
//! bounds-checked reader, so a hostile import table cannot read out of bounds.

#![deny(clippy::arithmetic_side_effects)]

use crate::pe::reader::Reader;
use crate::pe::sections::{rva_to_offset, Section};
use crate::pe::PeFile;

/// Hard caps: a hostile file must not be able to make us walk forever.
const MAX_DLLS: usize = 4096;
const MAX_IMPORTS_PER_DLL: usize = 65536;
const MAX_NAME_LEN: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ImportedDll {
    pub name: String,
    pub functions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ImportTable {
    pub dlls: Vec<ImportedDll>,
    /// Non-fatal problems encountered while walking the table.
    pub warnings: Vec<String>,
}

fn read_cstr(buf: &[u8], offset: usize) -> Result<String, String> {
    if offset >= buf.len() {
        return Err(format!("string offset {offset:#x} beyond file"));
    }
    let mut end = offset;
    let cap = buf.len().min(offset.saturating_add(MAX_NAME_LEN));
    while end < cap && buf[end] != 0 {
        end = end.saturating_add(1);
    }
    if end == cap && end < buf.len() && buf[end] != 0 {
        return Err(format!("unterminated string at {offset:#x}"));
    }
    String::from_utf8(buf[offset..end].to_vec()).map_err(|_| format!("non-ASCII name at {offset:#x}"))
}

/// Parse the import directory of `pe` located in `buf`.
pub fn parse_imports(buf: &[u8], pe: &PeFile) -> Result<ImportTable, String> {
    let mut warnings = Vec::new();
    let dir = match pe.directory(crate::pe::headers::dir::IMPORT) {
        Some(d) if d.is_present() => d.clone(),
        _ => return Ok(ImportTable { dlls: Vec::new(), warnings }),
    };

    let mut table_offset = match rva_to_offset(&pe.sections, dir.virtual_address) {
        Some(o) => o,
        None => {
            warnings.push(format!(
                "import directory RVA {:#x} is not mapped by any section",
                dir.virtual_address
            ));
            return Ok(ImportTable { dlls: Vec::new(), warnings });
        }
    };

    let mut dlls = Vec::new();
    for _ in 0..MAX_DLLS {
        // IMAGE_IMPORT_DESCRIPTOR is 20 bytes.
        let (start, end) = crate::pe::reader::checked_range(buf.len(), table_offset, 20)
            .ok_or_else(|| {
                format!("import descriptor at {table_offset:#x} out of bounds")
            })?;
        let mut r = Reader::new(&buf[start..end]);
        let original_first_thunk = r.read_u32().map_err(|e| e.to_string())?;
        let _time_date_stamp = r.read_u32().map_err(|e| e.to_string())?;
        let _forwarder_chain = r.read_u32().map_err(|e| e.to_string())?;
        let name_rva = r.read_u32().map_err(|e| e.to_string())?;
        let first_thunk = r.read_u32().map_err(|e| e.to_string())?;

        // All-zero descriptor terminates the array.
        if original_first_thunk == 0 && name_rva == 0 && first_thunk == 0 {
            break;
        }

        let dll_name = match rva_to_offset(&pe.sections, name_rva) {
            Some(off) => read_cstr(buf, off).unwrap_or_else(|e| {
                warnings.push(e.clone());
                format!("<unparsable:{name_rva:#x}>")
            }),
            None => {
                warnings.push(format!("import name RVA {name_rva:#x} unmapped"));
                format!("<unmapped:{name_rva:#x}>")
            }
        };

        // Walk the thunk array (use OFT when present, else FT).
        let thunk_rva = if original_first_thunk != 0 {
            original_first_thunk
        } else {
            first_thunk
        };
        let functions = walk_thunks(buf, pe, thunk_rva, &mut warnings);

        dlls.push(ImportedDll {
            name: dll_name,
            functions,
        });

        table_offset = table_offset.saturating_add(20);
    }

    if dlls.len() == MAX_DLLS {
        warnings.push(format!("import descriptor list truncated at {MAX_DLLS} entries"));
    }

    Ok(ImportTable { dlls, warnings })
}

fn walk_thunks(
    buf: &[u8],
    pe: &PeFile,
    thunk_rva: u32,
    warnings: &mut Vec<String>,
) -> Vec<String> {
    let mut out = Vec::new();
    let Some(mut off) = rva_to_offset(&pe.sections, thunk_rva) else {
        warnings.push(format!("thunk RVA {thunk_rva:#x} unmapped"));
        return out;
    };
    let is_plus = pe.is_pe32_plus();
    let entry_size = if is_plus { 8 } else { 4 };

    for _ in 0..MAX_IMPORTS_PER_DLL {
        let Some((start, end)) = crate::pe::reader::checked_range(buf.len(), off, entry_size)
        else {
            warnings.push(format!("thunk array at {off:#x} out of bounds"));
            break;
        };
        let mut r = Reader::new(&buf[start..end]);
        let raw = if is_plus {
            r.read_u64().unwrap_or(0)
        } else {
            u64::from(r.read_u32().unwrap_or(0))
        };
        if raw == 0 {
            break;
        }

        let ordinal_flag: u64 = if is_plus { 1 << 63 } else { 1 << 31 };
        if raw & ordinal_flag != 0 {
            // Imported by ordinal.
            let ord = raw & 0xFFFF;
            out.push(format!("#ord{ord}"));
        } else {
            // Imported by name: raw is an RVA of IMAGE_IMPORT_BY_NAME.
            let name_rva = (raw & 0x7FFF_FFFF) as u32;
            match rva_to_offset(&pe.sections, name_rva) {
                Some(no) => {
                    // Skip the 2-byte hint field, then read the name.
                    let name_off = no.saturating_add(2);
                    match read_cstr(buf, name_off) {
                        Ok(n) => out.push(n),
                        Err(e) => {
                            warnings.push(e);
                            out.push(format!("<badname:{name_rva:#x}>"));
                        }
                    }
                }
                None => {
                    warnings.push(format!("import-by-name RVA {name_rva:#x} unmapped"));
                    out.push(format!("<unmapped:{name_rva:#x}>"));
                }
            }
        }
        off = off.saturating_add(entry_size);
    }

    out
}

/// Convenience: sections helper re-export so callers don't need both imports.
#[allow(dead_code)]
pub fn map_rva(sections: &[Section], rva: u32) -> Option<usize> {
    rva_to_offset(sections, rva)
}
