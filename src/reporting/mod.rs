pub mod html;
pub mod json;
pub mod terminal;

use crate::analysis::indicators::AnalysisReport;
use crate::cli::OutputFormat;
use crate::pe::PeFile;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct FileMetadata {
    pub path: String,
    pub size: usize,
    pub sha256: String,
    pub format: String,
    pub machine: String,
    pub sections: usize,
    pub entry_point: String,
}

/// The complete report document shared by all output formats.
#[derive(Debug, Serialize)]
pub struct Report {
    pub tool: String,
    pub version: String,
    pub file: FileMetadata,
    pub analysis: AnalysisReport,
}

pub fn render(
    report: &Report,
    format: OutputFormat,
    out: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    match format {
        OutputFormat::Terminal => terminal::render(report, out),
        OutputFormat::Json => json::render(report, out),
        OutputFormat::Html => html::render(report, out),
    }
}

pub fn build(path: &str, buf: &[u8], pe: &PeFile, sha256: String, include_sections: bool) -> Report {
    let analysis = crate::analysis::indicators::analyze(buf, pe, include_sections);
    Report {
        tool: "Cadaver".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        file: FileMetadata {
            path: path.to_string(),
            size: buf.len(),
            sha256,
            format: pe.format_name().to_string(),
            machine: pe.coff.machine_name().to_string(),
            sections: pe.sections.len(),
            entry_point: format!("{:#010x}", pe.optional.address_of_entry_point),
        },
        analysis,
    }
}
