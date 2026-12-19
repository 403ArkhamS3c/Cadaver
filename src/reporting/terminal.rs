//! Terminal report renderer.

use super::Report;
use crate::analysis::indicators::Severity;
use std::io::Write;

pub fn render(report: &Report, out: &mut dyn Write) -> std::io::Result<()> {
    let f = &report.file;
    writeln!(out, "╔══ Cadaver Analysis Report ══════════════════════════╗")?;
    writeln!(out, "  file      : {}", f.path)?;
    writeln!(out, "  size      : {} bytes", f.size)?;
    writeln!(out, "  sha256    : {}", f.sha256)?;
    writeln!(out, "  format    : {} ({})", f.format, f.machine)?;
    writeln!(out, "  sections  : {}", f.sections)?;
    writeln!(out, "  entry     : {}", f.entry_point)?;
    writeln!(out)?;

    let a = &report.analysis;

    if !a.section_entropy.is_empty() {
        writeln!(out, "== Section Entropy ==")?;
        for s in &a.section_entropy {
            writeln!(
                out,
                "  {:<8} {:>10} bytes  {:.3} bits/byte",
                s.name, s.size, s.entropy
            )?;
        }
        writeln!(out)?;
    }

    if !a.imports.dlls.is_empty() {
        writeln!(out, "== Imports ({} DLLs) ==", a.imports.dlls.len())?;
        for d in &a.imports.dlls {
            writeln!(out, "  {} ({} functions)", d.name, d.functions.len())?;
        }
        writeln!(out)?;
    }

    if !a.indicators.is_empty() {
        writeln!(out, "== Indicators ({}) ==", a.indicators.len())?;
        for ind in &a.indicators {
            let tag = match ind.severity {
                Severity::High => "[HIGH]  ",
                Severity::Medium => "[MED]   ",
                Severity::Low => "[LOW]   ",
                Severity::Info => "[INFO]  ",
            };
            writeln!(out, "  {tag}{} — {}", ind.id, ind.message)?;
            for e in ind.evidence.iter().take(8) {
                writeln!(out, "           · {e}")?;
            }
            if ind.evidence.len() > 8 {
                writeln!(out, "           · … {} more", ind.evidence.len() - 8)?;
            }
        }
        writeln!(out)?;
    } else {
        writeln!(out, "== Indicators ==\n  none\n")?;
    }

    if !a.anomalies.is_empty() {
        writeln!(out, "== Structural Anomalies ({}) ==", a.anomalies.len())?;
        for x in &a.anomalies {
            writeln!(out, "  ! {x}")?;
        }
        writeln!(out)?;
    }

    writeln!(
        out,
        "NOTE: indicators are evidence, not a verdict. This tool does not \
         label files malware/benign."
    )?;
    Ok(())
}
