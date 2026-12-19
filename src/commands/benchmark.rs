//! `cadaver benchmark` — measure parse + analysis throughput on a file.
//!
//! Reports wall-clock timing for the hot paths so Rust-vs-anything
//! comparisons (plan §6, Phase 6) have a reproducible harness.

use crate::commands::inspect::read_untrusted;
use crate::pe::PeFile;
use std::path::Path;
use std::time::Instant;

pub fn run(path: &Path, iterations: u32) -> Result<(), String> {
    let buf = read_untrusted(path)?;
    let iterations = iterations.clamp(1, 100_000);

    // Warm-up (also validates the file once).
    let pe = PeFile::parse(&buf).map_err(|e| format!("parse failed: {e}"))?;
    let _ = crate::analysis::indicators::analyze(&buf, &pe, true);

    // Parse-only benchmark.
    let start = Instant::now();
    for _ in 0..iterations {
        let r = PeFile::parse(std::hint::black_box(&buf));
        std::hint::black_box(r).map_err(|e| e.to_string())?;
    }
    let parse_total = start.elapsed();

    // Parse + full analysis benchmark.
    let start = Instant::now();
    for _ in 0..iterations {
        let p = PeFile::parse(&buf).map_err(|e| e.to_string())?;
        std::hint::black_box(crate::analysis::indicators::analyze(&buf, &p, true));
    }
    let full_total = start.elapsed();

    let per_parse = parse_total / iterations;
    let per_full = full_total / iterations;
    let mb = buf.len() as f64 / (1024.0 * 1024.0);
    let rate = mb / per_parse.as_secs_f64();

    println!("benchmark: {} ({} bytes, {iterations} iterations)", path.display(), buf.len());
    println!("  parse only       : {per_parse:?} / file  ({rate:.1} MiB/s)");
    println!("  parse + analysis : {per_full:?} / file");
    println!(
        "  analysis overhead: {:?} / file",
        per_full.saturating_sub(per_parse)
    );
    println!();
    println!("note: timings are wall-clock on this machine; treat as relative, not absolute.");
    Ok(())
}
