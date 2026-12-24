//! Cadaver library — static analysis of Windows PE files without
//! executing them.
//!
//! Safety first: input files are NEVER executed; they are treated as
//! untrusted byte buffers. All parsing goes through the bounds-checked
//! reader in [`pe::reader`].

pub mod analysis;
pub mod cli;
pub mod commands;
pub mod fixtures;
pub mod loader;
pub mod pe;
pub mod reporting;
pub mod serve;

/// SHA-256 of a byte slice, lowercase hex.
pub fn sha256_hex(buf: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(buf);
    h.finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
}
