//! Synthetic PE fixture factory (§10: "menggunakan synthetic PE fixtures
//! untuk pengujian awal").
//!
//! Fixtures are built programmatically — no binary blobs live in the repo,
//! and every mutation is explicit. Used by `cadaver verify`, the
//! integration tests and the property tests.

#![allow(clippy::arithmetic_side_effects)]

/// Build a minimal but structurally valid PE (PE32 or PE32+) in memory.
pub fn minimal_pe(pe32_plus: bool) -> Vec<u8> {
    let mut b = Vec::new();

    // --- DOS header (64 bytes) ---
    b.extend_from_slice(b"MZ");
    b.extend_from_slice(&[0u8; 58]); // pad to e_lfanew
    b.extend_from_slice(&64u32.to_le_bytes()); // e_lfanew = 0x40

    // --- PE signature ---
    b.extend_from_slice(b"PE\0\0");

    // --- COFF header (20 bytes) ---
    b.extend_from_slice(&0x8664u16.to_le_bytes()); // machine x86-64
    b.extend_from_slice(&1u16.to_le_bytes()); // 1 section
    b.extend_from_slice(&0u32.to_le_bytes()); // timestamp
    b.extend_from_slice(&0u32.to_le_bytes()); // symtab ptr
    b.extend_from_slice(&0u32.to_le_bytes()); // num syms
    let opt_size: u16 = if pe32_plus { 240 } else { 224 };
    b.extend_from_slice(&opt_size.to_le_bytes());
    b.extend_from_slice(&0x22u16.to_le_bytes()); // characteristics

    // --- Optional header ---
    if pe32_plus {
        b.extend_from_slice(&0x20Bu16.to_le_bytes());
    } else {
        b.extend_from_slice(&0x10Bu16.to_le_bytes());
    }
    b.push(14); // major linker
    b.push(0); // minor linker
    b.extend_from_slice(&0u32.to_le_bytes()); // size of code
    b.extend_from_slice(&0u32.to_le_bytes()); // size of init data
    b.extend_from_slice(&0u32.to_le_bytes()); // size of uninit data
    b.extend_from_slice(&0x1000u32.to_le_bytes()); // entry point
    b.extend_from_slice(&0x1000u32.to_le_bytes()); // base of code
    if !pe32_plus {
        b.extend_from_slice(&0x1000u32.to_le_bytes()); // base of data
        b.extend_from_slice(&0x00400000u32.to_le_bytes()); // image base
    } else {
        b.extend_from_slice(&0x140000000u64.to_le_bytes()); // image base
    }
    b.extend_from_slice(&0x1000u32.to_le_bytes()); // section alignment
    b.extend_from_slice(&0x200u32.to_le_bytes()); // file alignment
    b.extend_from_slice(&6u16.to_le_bytes()); // major OS
    b.extend_from_slice(&0u16.to_le_bytes()); // minor OS
    b.extend_from_slice(&0u16.to_le_bytes()); // major image
    b.extend_from_slice(&0u16.to_le_bytes()); // minor image
    b.extend_from_slice(&6u16.to_le_bytes()); // major subsystem
    b.extend_from_slice(&0u16.to_le_bytes()); // minor subsystem
    b.extend_from_slice(&0u32.to_le_bytes()); // win32 version
    b.extend_from_slice(&0x2000u32.to_le_bytes()); // size of image
    b.extend_from_slice(&0x200u32.to_le_bytes()); // size of headers
    b.extend_from_slice(&0u32.to_le_bytes()); // checksum
    b.extend_from_slice(&3u16.to_le_bytes()); // subsystem CUI
    b.extend_from_slice(&0u16.to_le_bytes()); // dll characteristics
    if pe32_plus {
        b.extend_from_slice(&0x100000u64.to_le_bytes()); // stack reserve
        b.extend_from_slice(&0x1000u64.to_le_bytes()); // stack commit
        b.extend_from_slice(&0x100000u64.to_le_bytes()); // heap reserve
        b.extend_from_slice(&0x1000u64.to_le_bytes()); // heap commit
    } else {
        b.extend_from_slice(&0x100000u32.to_le_bytes());
        b.extend_from_slice(&0x1000u32.to_le_bytes());
        b.extend_from_slice(&0x100000u32.to_le_bytes());
        b.extend_from_slice(&0x1000u32.to_le_bytes());
    }
    b.extend_from_slice(&0u32.to_le_bytes()); // loader flags
    b.extend_from_slice(&16u32.to_le_bytes()); // number of rva and sizes
    for _ in 0..16 {
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
    }

    // --- Section table (40 bytes) ---
    b.extend_from_slice(b".text\0\0\0");
    b.extend_from_slice(&0x100u32.to_le_bytes()); // virtual size
    b.extend_from_slice(&0x1000u32.to_le_bytes()); // virtual address
    b.extend_from_slice(&0x200u32.to_le_bytes()); // raw size
    b.extend_from_slice(&0x200u32.to_le_bytes()); // raw ptr (aligned)
    b.extend_from_slice(&0u32.to_le_bytes()); // relocs
    b.extend_from_slice(&0u32.to_le_bytes()); // linenumbers
    b.extend_from_slice(&0u16.to_le_bytes()); // num relocs
    b.extend_from_slice(&0u16.to_le_bytes()); // num lnums
    b.extend_from_slice(&0x60000020u32.to_le_bytes()); // code|exec|read

    // Pad headers to 0x200 (file alignment), then raw section data.
    while b.len() < 0x200 {
        b.push(0);
    }
    b.extend_from_slice(&[0xC3u8; 0x200]); // ret + padding
    b
}

/// Corrupt the DOS magic.
pub fn with_bad_magic(mut pe: Vec<u8>) -> Vec<u8> {
    pe[0] = b'X';
    pe
}

/// Point e_lfanew beyond the file.
pub fn with_lfanew_beyond_eof(mut pe: Vec<u8>) -> Vec<u8> {
    pe[0x3C..0x40].copy_from_slice(&0xFFFFFFF0u32.to_le_bytes());
    pe
}

/// Truncate the file in half.
pub fn truncated(pe: &[u8]) -> Vec<u8> {
    pe[..pe.len() / 2].to_vec()
}

/// Corrupt the PE signature (bytes at e_lfanew).
pub fn with_bad_pe_signature(mut pe: Vec<u8>) -> Vec<u8> {
    let off = 0x3Cusize;
    let lfanew = u32::from_le_bytes([pe[off], pe[off + 1], pe[off + 2], pe[off + 3]]) as usize;
    if lfanew + 4 <= pe.len() {
        pe[lfanew..lfanew + 4].copy_from_slice(b"NE\0\0");
    }
    pe
}

/// Corrupt the optional header magic.
pub fn with_bad_optional_magic(mut pe: Vec<u8>) -> Vec<u8> {
    let off = 0x3Cusize;
    let lfanew = u32::from_le_bytes([pe[off], pe[off + 1], pe[off + 2], pe[off + 3]]) as usize;
    let opt = lfanew + 24; // sig 4 + coff 20
    if opt + 2 <= pe.len() {
        pe[opt] = 0xFF;
        pe[opt + 1] = 0xFF;
    }
    pe
}

/// Set the section's PointerToRawData far beyond EOF (raw-data check).
pub fn with_raw_data_beyond_eof(mut pe: Vec<u8>) -> Vec<u8> {
    // Section table starts at 0x40 + 4 + 20 + optional_size(240/224).
    // PointerToRawData is at section header offset +20.
    let off = 0x3Cusize;
    let lfanew = u32::from_le_bytes([pe[off], pe[off + 1], pe[off + 2], pe[off + 3]]) as usize;
    let opt_size = u16::from_le_bytes([pe[lfanew + 20], pe[lfanew + 21]]) as usize;
    let sect = lfanew + 24 + opt_size;
    let ptr = sect + 20;
    if ptr + 4 <= pe.len() {
        pe[ptr..ptr + 4].copy_from_slice(&0x00FFF000u32.to_le_bytes());
    }
    pe
}

/// Declare an implausible section count.
pub fn with_huge_section_count(mut pe: Vec<u8>) -> Vec<u8> {
    let off = 0x3Cusize;
    let lfanew = u32::from_le_bytes([pe[off], pe[off + 1], pe[off + 2], pe[off + 3]]) as usize;
    // NumberOfSections is at COFF offset +2.
    let ns = lfanew + 4 + 2;
    if ns + 2 <= pe.len() {
        pe[ns..ns + 2].copy_from_slice(&5000u16.to_le_bytes());
    }
    pe
}
