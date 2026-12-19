//! `cadaver hash` — SHA-256 (and quick SHA-256 of first/last 1 MiB for
//! large files, useful as a quick identity check).

use crate::commands::inspect::read_untrusted;
use crate::commands::analyze::sha256_hex;
use std::path::Path;

pub fn run(path: &Path) -> Result<(), String> {
    let buf = read_untrusted(path)?;
    println!("sha256 : {}", sha256_hex(&buf));
    println!("size   : {} bytes", buf.len());

    // Partial digests help when triaging large corpora.
    const CHUNK: usize = 1024 * 1024;
    if buf.len() > CHUNK {
        let head = &buf[..CHUNK];
        let tail = &buf[buf.len() - CHUNK..];
        println!("sha256(first 1 MiB) : {}", sha256_hex(head));
        println!("sha256(last 1 MiB)  : {}", sha256_hex(tail));
    }
    Ok(())
}
