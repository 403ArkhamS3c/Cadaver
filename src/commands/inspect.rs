//! `cadaver inspect` — print the PE structure.

use crate::pe::PeFile;
use std::path::Path;

/// Read an untrusted file with a hard size cap.
pub fn read_untrusted(path: &Path) -> Result<Vec<u8>, String> {
    const MAX_SIZE: u64 = 512 * 1024 * 1024; // 512 MiB input cap (§10)
    let meta = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.len() > MAX_SIZE {
        return Err(format!(
            "input too large: {} bytes (max {MAX_SIZE})",
            meta.len()
        ));
    }
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn run(path: &Path) -> Result<(), String> {
    let buf = read_untrusted(path)?;
    let pe = PeFile::parse(&buf).map_err(|e| format!("parse failed: {e}"))?;

    println!("file          : {}", path.display());
    println!("size          : {} bytes", buf.len());
    println!("format        : {}", pe.format_name());
    println!();
    println!("== DOS Header ==");
    println!("  magic       : MZ");
    println!("  e_lfanew    : {:#x}", pe.dos.lfanew);
    println!();
    println!("== COFF Header ==");
    println!(
        "  machine     : {:#06x} ({})",
        pe.coff.machine,
        pe.coff.machine_name()
    );
    println!("  sections    : {}", pe.coff.number_of_sections);
    println!("  timestamp   : {:#x}", pe.coff.time_date_stamp);
    println!("  opt size    : {} bytes", pe.coff.size_of_optional_header);
    println!("  flags       : {:#06x}", pe.coff.characteristics);
    println!();
    println!("== Optional Header ({}) ==", pe.format_name());
    println!(
        "  entry point : {:#010x}",
        pe.optional.address_of_entry_point
    );
    println!("  image base  : {:#018x}", pe.optional.image_base);
    println!("  sect align  : {:#x}", pe.optional.section_alignment);
    println!("  file align  : {:#x}", pe.optional.file_alignment);
    println!("  image size  : {:#x}", pe.optional.size_of_image);
    println!("  headers     : {:#x}", pe.optional.size_of_headers);
    println!("  checksum    : {:#010x}", pe.optional.check_sum);
    println!(
        "  subsystem   : {} ({})",
        pe.optional.subsystem,
        pe.optional.subsystem_name()
    );
    println!(
        "  dll flags   : {:#06x}",
        pe.optional.dll_characteristics
    );
    println!(
        "  directories : {} declared, {} parsed",
        pe.optional.number_of_rva_and_sizes,
        pe.optional.data_directories.len()
    );
    println!();
    println!("== Data Directories ==");
    const NAMES: [&str; 16] = [
        "export",
        "import",
        "resource",
        "exception",
        "security",
        "basereloc",
        "debug",
        "architecture",
        "globalptr",
        "tls",
        "load_config",
        "bound_import",
        "iat",
        "delay_import",
        "clr_runtime",
        "reserved",
    ];
    for (i, d) in pe.optional.data_directories.iter().enumerate() {
        if d.is_present() {
            println!(
                "  [{i:2}] {name:<14} va={:#010x} size={:#010x}",
                d.virtual_address,
                d.size,
                name = NAMES.get(i).copied().unwrap_or("?")
            );
        }
    }
    println!();
    println!("== Sections ==");
    println!(
        "  {:<8} {:>10} {:>10} {:>10} {:>10} {:>6}",
        "name", "vaddr", "vsize", "rawptr", "rawsize", "perm"
    );
    for s in &pe.sections {
        println!(
            "  {:<8} {:#010x} {:#010x} {:#010x} {:#010x} {:>6}",
            s.name,
            s.virtual_address,
            s.virtual_size,
            s.pointer_to_raw_data,
            s.size_of_raw_data,
            s.flags().permissions()
        );
    }

    let anomalies = crate::pe::validate::collect_anomalies(&pe, &buf);
    if !anomalies.is_empty() {
        println!();
        println!("== Structural Anomalies ({}) ==", anomalies.len());
        for a in &anomalies {
            println!("  ! {a:?}");
        }
    }

    Ok(())
}
