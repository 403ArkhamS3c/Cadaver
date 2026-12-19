//! HTML report renderer (self-contained, no external assets).

use super::Report;
use crate::analysis::indicators::Severity;
use std::io::Write;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn render(report: &Report, out: &mut dyn Write) -> std::io::Result<()> {
    let f = &report.file;
    let a = &report.analysis;

    let mut rows = String::new();
    for ind in &a.indicators {
        let (cls, label) = match ind.severity {
            Severity::High => ("high", "HIGH"),
            Severity::Medium => ("med", "MEDIUM"),
            Severity::Low => ("low", "LOW"),
            Severity::Info => ("info", "INFO"),
        };
        rows.push_str(&format!(
            "<tr class=\"{cls}\"><td><span class=\"badge {cls}\">{label}</span></td>\
             <td><code>{}</code></td><td>{}<ul>{}</ul></td></tr>",
            esc(&ind.id),
            esc(&ind.message),
            ind.evidence
                .iter()
                .map(|e| format!("<li>{}</li>", esc(e)))
                .collect::<String>()
        ));
    }
    if rows.is_empty() {
        rows.push_str("<tr><td colspan=\"3\">No indicators.</td></tr>");
    }

    let mut entropy_rows = String::new();
    for s in &a.section_entropy {
        entropy_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{:.3}</td></tr>",
            esc(&s.name),
            s.size,
            s.entropy
        ));
    }

    let mut import_rows = String::new();
    for d in &a.imports.dlls {
        import_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
            esc(&d.name),
            d.functions.len(),
            esc(&d.functions.join(", "))
        ));
    }

    write!(
        out,
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Cadaver Report — {path}</title>
<style>
body {{ font-family: system-ui, sans-serif; margin: 2rem auto; max-width: 60rem; color: #1a1a1a; }}
h1 {{ border-bottom: 2px solid #333; padding-bottom: .4rem; }}
table {{ border-collapse: collapse; width: 100%; margin: 1rem 0; }}
th, td {{ border: 1px solid #ccc; padding: .45rem .6rem; text-align: left; vertical-align: top; font-size: .92rem; }}
th {{ background: #f0f0f0; }}
code {{ font-size: .88em; }}
.badge {{ padding: .1rem .45rem; border-radius: .3rem; color: #fff; font-size: .78em; font-weight: 600; }}
.badge.high {{ background: #b91c1c; }} .badge.med {{ background: #c2410c; }}
.badge.low {{ background: #a16207; }} .badge.info {{ background: #3b82f6; }}
tr.high {{ background: #fee2e2; }} tr.med {{ background: #ffedd5; }}
.note {{ background: #fffbeb; border: 1px solid #fcd34d; padding: .7rem 1rem; margin-top: 1.5rem; font-size: .9rem; }}
.meta td:first-child {{ font-weight: 600; width: 9rem; background: #fafafa; }}
</style>
</head>
<body>
<h1>Cadaver Analysis Report</h1>
<table class="meta">
<tr><td>File</td><td>{path}</td></tr>
<tr><td>Size</td><td>{size} bytes</td></tr>
<tr><td>SHA-256</td><td><code>{sha}</code></td></tr>
<tr><td>Format</td><td>{fmt} ({machine})</td></tr>
<tr><td>Sections</td><td>{sections}</td></tr>
<tr><td>Entry point</td><td><code>{entry}</code></td></tr>
</table>

<h2>Indicators</h2>
<table>
<tr><th>Severity</th><th>ID</th><th>Evidence</th></tr>
{rows}
</table>

<h2>Section Entropy</h2>
<table>
<tr><th>Section</th><th>Size (bytes)</th><th>Entropy (bits/byte)</th></tr>
{entropy_rows}
</table>

<h2>Imports</h2>
<table>
<tr><th>DLL</th><th>Functions</th><th>Names</th></tr>
{import_rows}
</table>

<div class="note"><strong>Note:</strong> indicators are evidence, not a verdict.
This report does not label the file malware or benign. Cadaver is a
research tool and is not an antivirus.</div>
</body>
</html>
"#,
        path = esc(&f.path),
        size = f.size,
        sha = esc(&f.sha256),
        fmt = esc(&f.format),
        machine = esc(&f.machine),
        sections = f.sections,
        entry = esc(&f.entry_point),
        rows = rows,
        entropy_rows = entropy_rows,
        import_rows = import_rows,
    )
}
