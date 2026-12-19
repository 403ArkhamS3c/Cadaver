//! Integration tests: valid fixtures parse, malformed fixtures are rejected
//! cleanly, and the parser never panics.

use cadaver::fixtures;
use cadaver::pe::PeFile;

#[test]
fn parses_valid_pe32_plus() {
    let pe = PeFile::parse(&fixtures::minimal_pe(true)).expect("PE32+ should parse");
    assert!(pe.is_pe32_plus());
    assert_eq!(pe.sections.len(), 1);
    assert_eq!(pe.sections[0].name, ".text");
    assert_eq!(pe.optional.section_alignment, 0x1000);
    assert_eq!(pe.optional.file_alignment, 0x200);
    assert_eq!(pe.optional.data_directories.len(), 16);
}

#[test]
fn parses_valid_pe32() {
    let pe = PeFile::parse(&fixtures::minimal_pe(false)).expect("PE32 should parse");
    assert!(!pe.is_pe32_plus());
    assert!(pe.optional.base_of_data.is_some());
    assert_eq!(pe.optional.image_base, 0x0040_0000);
}

#[test]
fn rejects_empty() {
    assert!(PeFile::parse(&[]).is_err());
}

#[test]
fn rejects_all_truncations_without_panic() {
    // Truncating a valid PE at EVERY byte offset must never panic and must
    // either parse (if the cut falls in padding) or error cleanly.
    let full = fixtures::minimal_pe(true);
    for cut in 0..full.len() {
        let slice = &full[..cut];
        let result = std::panic::catch_unwind(|| PeFile::parse(slice));
        assert!(result.is_ok(), "parser panicked at cut={cut}");
        if cut < 0x40 + 4 + 20 {
            // Too short to possibly hold the headers we require.
            assert!(result.unwrap().is_err(), "cut={cut} unexpectedly parsed");
        }
    }
}

#[test]
fn rejects_malformed_fixtures() {
    let base = fixtures::minimal_pe(true);
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("bad magic", fixtures::with_bad_magic(base.clone())),
        ("bad pe sig", fixtures::with_bad_pe_signature(base.clone())),
        (
            "bad optional magic",
            fixtures::with_bad_optional_magic(base.clone()),
        ),
        ("truncated", fixtures::truncated(&base)),
        (
            "lfanew beyond eof",
            fixtures::with_lfanew_beyond_eof(base.clone()),
        ),
        (
            "raw beyond eof",
            fixtures::with_raw_data_beyond_eof(base.clone()),
        ),
        (
            "huge section count",
            fixtures::with_huge_section_count(base.clone()),
        ),
    ];
    for (name, data) in cases {
        let result = std::panic::catch_unwind(|| PeFile::parse(&data));
        assert!(result.is_ok(), "case '{name}': parser panicked");
        assert!(
            result.unwrap().is_err(),
            "case '{name}': malformed input was accepted"
        );
    }
}

#[test]
fn garbage_never_panics() {
    // Deterministic pseudo-random garbage.
    for seed in 0..200u64 {
        let mut x = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let len = (x % 2048) as usize;
        let mut buf = Vec::with_capacity(len);
        for _ in 0..len {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            buf.push((x >> 33) as u8);
        }
        // Sprinkle MZ so we exercise deeper paths.
        if buf.len() > 0x44 {
            buf[0] = b'M';
            buf[1] = b'Z';
        }
        let r = std::panic::catch_unwind(|| PeFile::parse(&buf));
        assert!(r.is_ok(), "parser panicked on seed={seed}");
    }
}

#[test]
fn section_bounds_are_checked() {
    let pe = PeFile::parse(&fixtures::minimal_pe(true)).unwrap();
    let s = &pe.sections[0];
    // Raw data [0x200, 0x400) must be inside the 0x400-byte file.
    assert_eq!(s.raw_range(), Some((0x200, 0x200)));
    assert_eq!(fixtures::minimal_pe(true).len(), 0x400);
}

#[test]
fn rva_mapping_works() {
    use cadaver::pe::sections::rva_to_offset;
    let pe = PeFile::parse(&fixtures::minimal_pe(true)).unwrap();
    // .text at VA 0x1000 → file offset 0x200.
    assert_eq!(rva_to_offset(&pe.sections, 0x1000), Some(0x200));
    assert_eq!(rva_to_offset(&pe.sections, 0x1004), Some(0x204));
    // Before any section → None.
    assert_eq!(rva_to_offset(&pe.sections, 0x0), None);
    // Beyond section extent → None.
    assert_eq!(rva_to_offset(&pe.sections, 0x5000), None);
}

#[test]
fn sha256_known_vector() {
    // SHA-256 of "abc" — well-known test vector.
    assert_eq!(
        cadaver::sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
