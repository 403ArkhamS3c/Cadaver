//! String inspection view (trace doc §8).
//!
//! Two views over the extracted strings:
//! - `--show-strings`: every string with its source offset (bounded)
//! - `--interesting-strings`: only strings matching known patterns,
//!   grouped by category
//!
//! Output is always bounded (`max_lines`) — a hostile file must not be able
//! to flood the terminal (trace doc §11.3).

use crate::analysis::strings::{ExtractedString, Encoding};
use owo_colors::OwoColorize;
use std::fmt::Write as _;

/// Maximum lines rendered by default.
pub const DEFAULT_MAX_LINES: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringCategory(pub &'static str);

/// Categorize a string by pattern (trace doc §5 stage 4).
pub fn categorize(s: &str) -> Option<StringCategory> {
    let lower = s.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Some(StringCategory("url"));
    }
    if lower.ends_with(".dll") || lower.ends_with(".exe") || lower.ends_with(".sys") {
        return Some(StringCategory("pe_ref"));
    }
    if s.starts_with("HKLM\\") || s.starts_with("HKCU\\") || s.starts_with("HKEY_") {
        return Some(StringCategory("registry"));
    }
    // Windows path or environment-variable reference: "C:\...", "\\server\share",
    // "%SystemRoot%". Require a closing '%' so format strings like "%pC@" do
    // not match.
    if s.starts_with("C:\\") || s.starts_with("\\\\") {
        return Some(StringCategory("path"));
    }
    if s.starts_with('%') && s.len() > 2 && s[1..].contains('%') {
        return Some(StringCategory("path"));
    }
    if looks_like_ip(s) {
        return Some(StringCategory("ip"));
    }
    if lower.contains(".onion") || lower.contains(".ru/") {
        return Some(StringCategory("suspicious_domain"));
    }
    if lower.contains("cmd.exe") || lower.contains("powershell") || lower.contains("wscript") {
        return Some(StringCategory("tooling"));
    }
    None
}

/// Conservative IPv4 check: 4 dot-separated decimal groups, each 0..=255.
fn looks_like_ip(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 || s.len() > 15 {
        return false;
    }
    parts.iter().all(|p| {
        !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u8>().is_ok()
    })
}

/// Render all extracted strings, bounded by `max_lines`.
pub fn render_all(strings: &[ExtractedString], max_lines: usize, color: bool) -> String {
    let mut out = String::new();
    let title = "== STRING EXTRACTION ==";
    let _ = writeln!(out, "{}", if color { title.bold().to_string() } else { title.to_string() });
    let _ = writeln!(out);

    for (idx, s) in strings.iter().enumerate() {
        if idx >= max_lines {
            let _ = writeln!(
                out,
                "  … truncated at {max_lines} strings ({} more not shown; use --max-strings)",
                strings.len() - idx
            );
            break;
        }
        let tag = match s.encoding {
            Encoding::Ascii => "ASCII",
            Encoding::Utf16Le => "UTF16LE",
        };
        let _ = writeln!(out, "[{tag}] offset={:#010x}", s.offset);
        let _ = writeln!(out, "  \"{}\"", s.value);
    }

    let ascii = strings
        .iter()
        .filter(|s| s.encoding == Encoding::Ascii)
        .count();
    let utf16 = strings.len() - ascii;
    let _ = writeln!(out);
    let _ = writeln!(out, "[SUMMARY]");
    let _ = writeln!(out, "  ASCII strings  : {ascii}");
    let _ = writeln!(out, "  UTF-16 strings : {utf16}");
    let _ = writeln!(out, "  Total          : {}", strings.len());
    out
}

/// Render only strings matching a category filter, grouped.
pub fn render_interesting(strings: &[ExtractedString], max_lines: usize, color: bool) -> String {
    let mut out = String::new();
    let title = "== INTERESTING STRINGS ==";
    let _ = writeln!(out, "{}", if color { title.bold().to_string() } else { title.to_string() });
    let _ = writeln!(out);

    // Group by category, preserving discovery order inside each group.
    let mut groups: Vec<(&'static str, Vec<&ExtractedString>)> = Vec::new();
    for s in strings {
        if let Some(cat) = categorize(&s.value) {
            match groups.iter_mut().find(|(name, _)| *name == cat.0) {
                Some((_, v)) => v.push(s),
                None => groups.push((cat.0, vec![s])),
            }
        }
    }

    if groups.is_empty() {
        let _ = writeln!(out, "  no strings matched interesting patterns");
        return out;
    }

    let mut shown = 0usize;
    for (name, items) in &groups {
        let _ = writeln!(out, "-- {name} ({}) --", items.len());
        for s in items {
            if shown >= max_lines {
                let _ = writeln!(out, "  … truncated at {max_lines} strings");
                return out;
            }
            let tag = match s.encoding {
                Encoding::Ascii => "ASCII",
                Encoding::Utf16Le => "UTF16LE",
            };
            let _ = writeln!(out, "[{tag}] offset={:#010x}  \"{}\"", s.offset, s.value);
            shown += 1;
        }
        let _ = writeln!(out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(offset: usize, v: &str) -> ExtractedString {
        ExtractedString {
            offset,
            value: v.to_string(),
            encoding: Encoding::Ascii,
        }
    }

    #[test]
    fn categories() {
        assert_eq!(categorize("http://evil.example/a").map(|c| c.0), Some("url"));
        assert_eq!(categorize("kernel32.dll").map(|c| c.0), Some("pe_ref"));
        assert_eq!(categorize("HKLM\\Software\\Evil").map(|c| c.0), Some("registry"));
        assert_eq!(categorize("C:\\Windows\\System32").map(|c| c.0), Some("path"));
        assert_eq!(categorize("%SystemRoot%\\system32").map(|c| c.0), Some("path"));
        assert_eq!(categorize("\\\\server\\share").map(|c| c.0), Some("path"));
        // Format strings must NOT be classified as paths.
        assert_eq!(categorize("%pC@").map(|c| c.0), None);
        assert_eq!(categorize("%08x").map(|c| c.0), None);
        assert_eq!(categorize("192.168.1.1").map(|c| c.0), Some("ip"));
        assert_eq!(categorize("powershell.exe -enc").map(|c| c.0), Some("tooling"));
        assert_eq!(categorize("just some text").map(|c| c.0), None);
        // Non-IP lookalikes rejected.
        assert_eq!(categorize("999.999.999.999").map(|c| c.0), None);
        assert_eq!(categorize("v1.2.3").map(|c| c.0), None);
    }

    #[test]
    fn all_view_is_bounded() {
        let strings: Vec<ExtractedString> = (0..500).map(|i| s(i * 10, "AAAAAAAA")).collect();
        let rendered = render_all(&strings, 20, false);
        let lines = rendered.lines().count();
        assert!(lines < 60, "rendered {lines} lines for 500 strings");
        assert!(rendered.contains("truncated at 20"));
        assert!(rendered.contains("Total          : 500"));
    }

    #[test]
    fn interesting_view_groups() {
        let strings = vec![
            s(0x10, "http://evil.example/a"),
            s(0x20, "kernel32.dll"),
            s(0x30, "nothing here"),
            s(0x40, "C:\\Temp\\x"),
        ];
        let rendered = render_interesting(&strings, 100, false);
        assert!(rendered.contains("-- url (1) --"));
        assert!(rendered.contains("-- pe_ref (1) --"));
        assert!(rendered.contains("-- path (1) --"));
        assert!(!rendered.contains("nothing here"));
        assert!(rendered.contains("offset=0x00000010"));
    }
}
