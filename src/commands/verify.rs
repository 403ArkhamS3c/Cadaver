//! `cadaver verify` — self-check of the parser against known-good and
//! known-bad inputs (the fixture suite, §6).
//!
//! This is NOT formal verification; it is an integrity self-test: the parser
//! must accept valid fixtures and reject malformed ones with a clean error
//! (never a panic).

use crate::fixtures;
use crate::pe::PeFile;

pub fn run() -> Result<(), String> {
    let mut passed = 0usize;
    let mut failed = 0usize;

    let check = |name: &str, ok: bool, detail: &str, passed: &mut usize, failed: &mut usize| {
        if ok {
            println!("  [PASS] {name}");
            *passed += 1;
        } else {
            println!("  [FAIL] {name}: {detail}");
            *failed += 1;
        }
    };

    println!("Cadaver self-check\n");

    let pe32p = fixtures::minimal_pe(true);
    let pe32 = fixtures::minimal_pe(false);

    // 1. Valid PE32+ parses.
    match PeFile::parse(&pe32p) {
        Ok(pe) => check(
            "parse valid PE32+",
            pe.is_pe32_plus() && pe.sections.len() == 1,
            "unexpected structure",
            &mut passed,
            &mut failed,
        ),
        Err(e) => check(
            "parse valid PE32+",
            false,
            &e.to_string(),
            &mut passed,
            &mut failed,
        ),
    }

    // 2. Valid PE32 parses.
    match PeFile::parse(&pe32) {
        Ok(pe) => check(
            "parse valid PE32",
            !pe.is_pe32_plus() && pe.sections.len() == 1,
            "unexpected structure",
            &mut passed,
            &mut failed,
        ),
        Err(e) => check(
            "parse valid PE32",
            false,
            &e.to_string(),
            &mut passed,
            &mut failed,
        ),
    }

    // 3. Empty input rejected cleanly.
    check(
        "reject empty input",
        PeFile::parse(&[]).is_err(),
        "accepted empty input",
        &mut passed,
        &mut failed,
    );

    // 4. Bad DOS magic rejected.
    check(
        "reject bad DOS magic",
        PeFile::parse(&fixtures::with_bad_magic(pe32p.clone())).is_err(),
        "accepted bad magic",
        &mut passed,
        &mut failed,
    );

    // 5. Bad PE signature rejected.
    check(
        "reject bad PE signature",
        PeFile::parse(&fixtures::with_bad_pe_signature(pe32p.clone())).is_err(),
        "accepted bad signature",
        &mut passed,
        &mut failed,
    );

    // 6. Bad optional header magic rejected.
    check(
        "reject bad optional magic",
        PeFile::parse(&fixtures::with_bad_optional_magic(pe32p.clone())).is_err(),
        "accepted bad optional magic",
        &mut passed,
        &mut failed,
    );

    // 7. Truncated file rejected.
    check(
        "reject truncated file",
        PeFile::parse(&fixtures::truncated(&pe32p)).is_err(),
        "accepted truncated file",
        &mut passed,
        &mut failed,
    );

    // 8. e_lfanew beyond EOF rejected.
    check(
        "reject out-of-range e_lfanew",
        PeFile::parse(&fixtures::with_lfanew_beyond_eof(pe32p.clone())).is_err(),
        "accepted bogus e_lfanew",
        &mut passed,
        &mut failed,
    );

    // 9. Section raw data beyond EOF rejected.
    check(
        "reject raw data beyond EOF",
        PeFile::parse(&fixtures::with_raw_data_beyond_eof(pe32p.clone())).is_err(),
        "accepted raw data past EOF",
        &mut passed,
        &mut failed,
    );

    // 10. Implausible section count rejected.
    check(
        "reject implausible section count",
        PeFile::parse(&fixtures::with_huge_section_count(pe32p.clone())).is_err(),
        "accepted 5000 sections",
        &mut passed,
        &mut failed,
    );

    // 11. Random garbage must never panic.
    let garbage: Vec<u8> = (0..4096u32)
        .map(|i| (i.wrapping_mul(2654435761) >> 16) as u8)
        .collect();
    let r = std::panic::catch_unwind(|| PeFile::parse(&garbage));
    check(
        "no panic on garbage input",
        matches!(r, Ok(Ok(_)) | Ok(Err(_))),
        "parser panicked",
        &mut passed,
        &mut failed,
    );

    // 12. checked_range property suite (§9).
    use crate::pe::reader::checked_range;
    let props = [
        (checked_range(100, 0, 100), Some((0, 100))),
        (checked_range(100, 100, 0), Some((100, 100))),
        (checked_range(100, 50, 51), None),
        (checked_range(100, 101, 0), None),
        (checked_range(usize::MAX, usize::MAX, 2), None), // overflow
        (checked_range(0, 0, 0), Some((0, 0))),
    ];
    for (i, (got, want)) in props.iter().enumerate() {
        check(
            &format!("checked_range property case {i}"),
            got == want,
            &format!("got {got:?}, want {want:?}"),
            &mut passed,
            &mut failed,
        );
    }

    println!("\n{passed} passed, {failed} failed");
    if failed > 0 {
        return Err(format!("self-check failed: {failed} case(s)"));
    }
    Ok(())
}
