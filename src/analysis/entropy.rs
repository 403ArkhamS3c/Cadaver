//! Shannon entropy per section (§5.2).
//!
//! Floating-point math only; the strict checked-arithmetic policy applies to
//! the parser modules that index into untrusted buffers.

/// Shannon entropy of a byte slice, in bits per byte (0.0 ..= 8.0).
pub fn shannon_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut counts = [0u64; 256];
    for &b in data {
        counts[b as usize] = counts[b as usize].saturating_add(1);
    }
    let len = data.len() as f64;
    let mut h = 0.0f64;
    for &c in &counts {
        if c == 0 {
            continue;
        }
        let p = c as f64 / len;
        h -= p * p.log2();
    }
    h
}

/// Entropy thresholds used by the indicator engine.
pub const HIGH_ENTROPY: f64 = 7.0;
pub const VERY_HIGH_ENTROPY: f64 = 7.5;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_is_zero() {
        assert_eq!(shannon_entropy(&[]), 0.0);
    }

    #[test]
    fn uniform_is_max() {
        let all: Vec<u8> = (0..=255u8).collect();
        let h = shannon_entropy(&all);
        assert!((h - 8.0).abs() < 1e-9, "got {h}");
    }

    #[test]
    fn constant_is_zero() {
        assert_eq!(shannon_entropy(&[0xAA; 1024]), 0.0);
    }

    #[test]
    fn never_exceeds_8() {
        let data: Vec<u8> = (0..4096u32).map(|i| (i % 251) as u8).collect();
        let h = shannon_entropy(&data);
        assert!((0.0..=8.0).contains(&h), "got {h}");
    }
}
