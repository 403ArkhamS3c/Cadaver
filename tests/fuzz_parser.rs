//! Deterministic mutation fuzzer for the PE parser.
//!
//! `cargo-fuzz`/libFuzzer would require a nightly toolchain; this harness
//! gives the same guarantee we actually need for a parser of untrusted
//! input: **no panic, ever** — only `Ok` or a clean `ParseError`.
//!
//! Strategy:
//!  - seed corpus: valid PE32/PE32+ fixtures
//!  - mutations: byte flips, truncations, field-specific corruptions
//!    (e_lfanew, section count, optional size, raw pointers), splices
//!  - adversarial inputs: all-zeros, all-0xFF, sizes around boundaries
//!
//! Run one campaign with `cargo test --release --test fuzz_parser` or extend
//! iterations via `FUZZ_ITERS=100000 cargo test --release --test fuzz_parser`.

use cadaver::fixtures;
use cadaver::pe::PeFile;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// xorshift64* — deterministic, no external deps.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next() % n as u64) as usize
    }
}

fn parse_must_not_panic(data: &[u8], tag: &str) {
    let r = catch_unwind(AssertUnwindSafe(|| PeFile::parse(data)));
    match r {
        Ok(_) => {}
        Err(_) => panic!("parser panicked on {tag} (len={})", data.len()),
    }
}

fn mutate(rng: &mut Rng, base: &[u8]) -> Vec<u8> {
    let mut data = base.to_vec();
    if data.is_empty() {
        return data;
    }
    let rounds = 1 + rng.below(8);
    for _ in 0..rounds {
        if data.is_empty() {
            break;
        }
        match rng.below(7) {
            // 0: flip a random byte
            0 => {
                let i = rng.below(data.len());
                data[i] ^= 1u8 << rng.below(8);
            }
            // 1: random byte at random position
            1 => {
                let i = rng.below(data.len());
                data[i] = rng.next() as u8;
            }
            // 2: truncate
            2 => {
                let cut = rng.below(data.len());
                data.truncate(cut);
            }
            // 3: grow with garbage
            3 => {
                let extra = 1 + rng.below(64);
                for _ in 0..extra {
                    data.push(rng.next() as u8);
                }
            }
            // 4: corrupt a 4-byte field near the headers (structural hotspots)
            4 => {
                if data.len() > 0x60 {
                    let off = rng.below(0x60.min(data.len() - 3));
                    let v = (rng.next() as u32).to_le_bytes();
                    data[off..off + 4].copy_from_slice(&v);
                }
            }
            // 5: overwrite a u32 with a "hostile" value
            5 => {
                if data.len() > 8 {
                    let off = rng.below(data.len() - 3);
                    let hostile = [0xFFu8, 0xFF, 0xFF, 0x7F];
                    data[off..off + 4].copy_from_slice(&hostile);
                }
            }
            // 6: duplicate a chunk (splice-style)
            _ => {
                if data.len() > 16 {
                    let src = rng.below(data.len() / 2);
                    let avail = data.len() - src;
                    let len = 1 + rng.below(32).min(avail - 1);
                    let chunk: Vec<u8> = data[src..src + len].to_vec();
                    let at = rng.below(data.len());
                    data.splice(at..at, chunk);
                }
            }
        }
    }
    data
}

fn campaign(seed: u64, iterations: usize) {
    let mut rng = Rng(seed | 1); // never zero-state

    let corpus = vec![
        fixtures::minimal_pe(true),
        fixtures::minimal_pe(false),
        fixtures::with_bad_magic(fixtures::minimal_pe(true)),
        fixtures::truncated(&fixtures::minimal_pe(true)),
        fixtures::with_lfanew_beyond_eof(fixtures::minimal_pe(true)),
        fixtures::with_raw_data_beyond_eof(fixtures::minimal_pe(true)),
        fixtures::with_huge_section_count(fixtures::minimal_pe(true)),
        vec![0u8; 512],
        vec![0xFFu8; 512],
        b"MZ".to_vec(),
        b"MZ\0\0PE\0\0".to_vec(),
    ];

    for i in 0..iterations {
        let base = &corpus[rng.below(corpus.len())];
        let data = mutate(&mut rng, base);
        parse_must_not_panic(&data, &format!("mutation i={i} seed={seed}"));

        // Also interleave fully random buffers.
        if i % 4 == 0 {
            let len = rng.below(1024);
            let rand: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
            parse_must_not_panic(&rand, &format!("random i={i} seed={seed}"));
        }
    }
}

#[test]
fn fuzz_deterministic_campaign() {
    let iters: usize = std::env::var("FUZZ_ITERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000);
    campaign(0xDEAD_BEEF, iters);
}

#[test]
fn fuzz_second_seed_campaign() {
    let iters: usize = std::env::var("FUZZ_ITERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000)
        / 2;
    campaign(0x1234_5678, iters);
}

#[test]
fn fuzz_boundary_sizes() {
    // Sizes around the structural boundaries of the minimal PE.
    let base = fixtures::minimal_pe(true);
    for len in [
        0,
        1,
        2,
        63,
        64,
        65,
        67,
        68,
        69,
        88,
        89,
        0x100,
        0x104,
        0x105,
        0x180,
        0x181,
        0x200,
        0x3FF,
        0x400,
        0x401,
        base.len(),
    ] {
        if len <= base.len() {
            parse_must_not_panic(&base[..len], &format!("prefix len={len}"));
        }
        // Same length, but with the tail overwritten.
        let mut v = base.clone();
        if !v.is_empty() {
            let i = len.min(v.len() - 1);
            v[i] = 0xFF;
            parse_must_not_panic(&v, &format!("tail-ff len={len}"));
        }
    }
}
