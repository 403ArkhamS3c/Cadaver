//! JSON report renderer.

use super::Report;
use std::io::Write;

pub fn render(report: &Report, out: &mut dyn Write) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(report)
        .map_err(std::io::Error::other)?;
    writeln!(out, "{json}")
}
