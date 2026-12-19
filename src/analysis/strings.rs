//! Printable string extraction (§5.2).
//!
//! Scans raw bytes for runs of printable ASCII (and optional UTF-16LE runs),
//! with a minimum-length threshold.

#![deny(clippy::arithmetic_side_effects)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedString {
    pub offset: usize,
    pub value: String,
    pub encoding: Encoding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Ascii,
    Utf16Le,
}

impl Encoding {
    pub fn name(self) -> &'static str {
        match self {
            Encoding::Ascii => "ascii",
            Encoding::Utf16Le => "utf16le",
        }
    }
}

const DEFAULT_MIN_LEN: usize = 4;

fn is_printable(b: u8) -> bool {
    (0x20..0x7F).contains(&b) || b == b'\t' || b == b'\n' || b == b'\r'
}

/// Extract ASCII strings of at least `min_len` printable bytes.
pub fn extract_ascii(buf: &[u8], min_len: usize) -> Vec<ExtractedString> {
    let min_len = min_len.max(1);
    let mut out = Vec::new();
    let mut start: Option<usize> = None;

    for (i, &b) in buf.iter().enumerate() {
        if is_printable(b) {
            if start.is_none() {
                start = Some(i);
            }
        } else if let Some(s) = start.take() {
            let end = i;
            if end.saturating_sub(s) >= min_len {
                if let Ok(v) = std::str::from_utf8(&buf[s..end]) {
                    out.push(ExtractedString {
                        offset: s,
                        value: v.to_string(),
                        encoding: Encoding::Ascii,
                    });
                }
            }
        }
    }
    if let Some(s) = start {
        let end = buf.len();
        if end.saturating_sub(s) >= min_len {
            if let Ok(v) = std::str::from_utf8(&buf[s..end]) {
                out.push(ExtractedString {
                    offset: s,
                    value: v.to_string(),
                    encoding: Encoding::Ascii,
                });
            }
        }
    }
    out
}

/// Extract UTF-16LE strings (typical for Windows PE resources/paths).
pub fn extract_utf16le(buf: &[u8], min_len: usize) -> Vec<ExtractedString> {
    let min_len = min_len.max(1);
    let mut out = Vec::new();
    let mut run_start: Option<usize> = None;
    let mut units: Vec<u16> = Vec::new();

    // Walk 2-byte aligned code units; stop cleanly on odd tail.
    let mut i = 0usize;
    while i.saturating_add(1) < buf.len() {
        let unit = u16::from_le_bytes([buf[i], buf[i.saturating_add(1)]]);
        let printable = (0x20..0x7F).contains(&unit) || unit == 0x0009 || unit == 0x000A;
        if printable {
            if run_start.is_none() {
                run_start = Some(i);
            }
            units.push(unit);
        } else {
            if let Some(s) = run_start.take() {
                if units.len() >= min_len {
                    if let Ok(v) = String::from_utf16(&units) {
                        out.push(ExtractedString {
                            offset: s,
                            value: v,
                            encoding: Encoding::Utf16Le,
                        });
                    }
                }
            }
            units.clear();
        }
        i = i.saturating_add(2);
    }
    if let Some(s) = run_start {
        if units.len() >= min_len {
            if let Ok(v) = String::from_utf16(&units) {
                out.push(ExtractedString {
                    offset: s,
                    value: v,
                    encoding: Encoding::Utf16Le,
                });
            }
        }
    }
    out
}

/// Both encodings combined.
pub fn extract_all(buf: &[u8]) -> Vec<ExtractedString> {
    let mut all = extract_ascii(buf, DEFAULT_MIN_LEN);
    all.extend(extract_utf16le(buf, DEFAULT_MIN_LEN));
    all.sort_by_key(|s| s.offset);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_ascii_run() {
        let mut buf = vec![0x00, 0xFF, 0x01];
        buf.extend_from_slice(b"Hello World");
        buf.extend_from_slice(&[0x00, 0x00]);
        let found = extract_ascii(&buf, 4);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].value, "Hello World");
        assert_eq!(found[0].offset, 3);
    }

    #[test]
    fn respects_min_len() {
        let found = extract_ascii(b"ab\x00cdef\x00", 4);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].value, "cdef");
    }

    #[test]
    fn empty_input_no_panic() {
        assert!(extract_ascii(&[], 4).is_empty());
        assert!(extract_utf16le(&[], 4).is_empty());
        assert!(extract_utf16le(&[0x41], 4).is_empty()); // odd tail
    }

    #[test]
    fn utf16le_found() {
        let mut buf: Vec<u8> = Vec::new();
        for c in "Windows".encode_utf16() {
            buf.extend_from_slice(&c.to_le_bytes());
        }
        buf.push(0x00);
        let found = extract_utf16le(&buf, 4);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].value, "Windows");
    }
}
