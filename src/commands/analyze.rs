//! `cadaver analyze` — the 8-stage pipeline (trace doc §5).
//!
//! The pipeline emits [`AnalysisEvent`]s to whatever sink is provided; it
//! never prints stage/progress text itself (trace doc §10: separation of
//! concerns). Presentation is chosen by the caller via CLI flags.

use crate::analysis::indicators::{
    anomalies_stage, correlate_indicators, entropy_stage, imports_stage, strings_stage,
    AnalysisReport,
};
use crate::analysis::strings::{extract_ascii, extract_utf16le, Encoding};
use crate::cli::OutputFormat;
use crate::commands::inspect::read_untrusted;
use crate::loader::event::{AnalysisEvent, Level, Stage};
use crate::loader::sink::EventSink;
use crate::pe::PeFile;
use crate::reporting;
use sha2::{Digest, Sha256};
use std::io::IsTerminal;
use std::path::Path;
use std::time::Instant;

pub fn sha256_hex(buf: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(buf);
    h.finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
}

/// Run `f` while emitting function start/end events around it.
///
/// Timing is measured ONLY when the sink asked for it (`wants_timing`),
/// so standard mode pays nothing (trace doc §11.7).
fn traced<F, T>(sink: &mut dyn EventSink, stage: Stage, function: &'static str, f: F) -> T
where
    F: FnOnce() -> T,
{
    let functions = sink.wants_functions();
    if functions {
        sink.emit(&AnalysisEvent::FunctionStart { stage, function });
    }
    let timing = if functions && sink.wants_timing() {
        Some(Instant::now())
    } else {
        None
    };
    let out = f();
    if functions {
        sink.emit(&AnalysisEvent::FunctionEnd {
            stage,
            function,
            elapsed: timing.map(|t| t.elapsed()),
        });
    }
    out
}

/// Options controlling how the pipeline reports progress.
#[derive(Debug, Clone, Copy)]
pub struct AnalyzeOptions {
    pub include_sections: bool,
    /// Show all extracted strings with offsets (trace doc §8).
    pub show_strings: bool,
    /// Show only strings matching interesting patterns.
    pub interesting_strings: bool,
    /// Cap on displayed strings/events (bounded output, §11.3).
    pub max_strings: usize,
}

impl Default for AnalyzeOptions {
    fn default() -> Self {
        Self {
            include_sections: false,
            show_strings: false,
            interesting_strings: false,
            max_strings: crate::loader::strings_view::DEFAULT_MAX_LINES,
        }
    }
}

/// Analyze a file, emitting pipeline events to `sink`.
/// Returns the final report (rendered separately by the caller).
pub fn analyze_with_events(
    path: &Path,
    opts: &AnalyzeOptions,
    sink: &mut dyn EventSink,
) -> Result<AnalysisReport, String> {
    // --- Stage 1: FILE IDENTIFICATION ----------------------------------
    sink.emit(&AnalysisEvent::StageStart {
        stage: Stage::FileIdentification,
    });
    let buf = traced(sink, Stage::FileIdentification, "read_untrusted()", || {
        read_untrusted(path)
    })?;
    let sha = traced(sink, Stage::FileIdentification, "calculate_sha256()", || {
        sha256_hex(&buf)
    });
    sink.emit(&AnalysisEvent::Notice {
        level: Level::Info,
        message: format!("SHA-256 {}", &sha[..16.min(sha.len())]),
    });
    sink.emit(&AnalysisEvent::Notice {
        level: Level::Info,
        message: format!("{} bytes read as untrusted data", buf.len()),
    });
    sink.emit(&AnalysisEvent::StageEnd {
        stage: Stage::FileIdentification,
    });

    // --- Stage 2: PE STRUCTURE ANALYSIS --------------------------------
    sink.emit(&AnalysisEvent::StageStart {
        stage: Stage::PeStructure,
    });
    let pe = traced(sink, Stage::PeStructure, "PeFile::parse()", || {
        PeFile::parse(&buf)
    })
    .map_err(|e| format!("parse failed: {e}"))?;
    sink.emit(&AnalysisEvent::Notice {
        level: Level::Info,
        message: format!(
            "{} detected, {} sections",
            pe.format_name(),
            pe.sections.len()
        ),
    });
    sink.emit(&AnalysisEvent::StageEnd {
        stage: Stage::PeStructure,
    });

    // --- Stage 3: IMPORT ANALYSIS --------------------------------------
    sink.emit(&AnalysisEvent::StageStart {
        stage: Stage::ImportAnalysis,
    });
    let (imports, mut indicators) =
        traced(sink, Stage::ImportAnalysis, "parse_import_directory()", || {
            imports_stage(&buf, &pe)
        });
    sink.emit(&AnalysisEvent::Notice {
        level: Level::Info,
        message: format!("{} DLLs discovered", imports.dlls.len()),
    });
    if indicators
        .iter()
        .any(|i| i.id == "imports.suspicious_apis" || i.id == "imports.notable")
    {
        sink.emit(&AnalysisEvent::Notice {
            level: Level::Warn,
            message: "notable API imports detected".into(),
        });
    }
    sink.emit(&AnalysisEvent::StageEnd {
        stage: Stage::ImportAnalysis,
    });

    // --- Stage 4: STRING ANALYSIS --------------------------------------
    sink.emit(&AnalysisEvent::StageStart {
        stage: Stage::StringAnalysis,
    });
    let ascii_strings = traced(sink, Stage::StringAnalysis, "extract_ascii_strings()", || {
        extract_ascii(&buf, 4)
    });
    let utf16_strings = traced(
        sink,
        Stage::StringAnalysis,
        "extract_utf16_strings()",
        || extract_utf16le(&buf, 4),
    );
    let (string_samples, string_indicators) = traced(
        sink,
        Stage::StringAnalysis,
        "extract_and_categorize_strings()",
        || strings_stage(&buf),
    );
    let total_strings = ascii_strings.len() + utf16_strings.len();
    indicators.extend(string_indicators);

    // Emit raw string events for the loader to display (bounded by sink).
    if sink.wants_strings() {
        for s in ascii_strings.iter().chain(utf16_strings.iter()) {
            sink.emit(&AnalysisEvent::StringFound {
                encoding: match s.encoding {
                    Encoding::Ascii => "ASCII",
                    Encoding::Utf16Le => "UTF16LE",
                },
                offset: s.offset,
                value: s.value.clone(),
            });
        }
    }
    sink.emit(&AnalysisEvent::Notice {
        level: Level::Info,
        message: format!(
            "extraction completed: {} ASCII + {} UTF-16LE",
            ascii_strings.len(),
            utf16_strings.len()
        ),
    });
    sink.emit(&AnalysisEvent::StageEnd {
        stage: Stage::StringAnalysis,
    });

    // --- Stage 5: ENTROPY ANALYSIS -------------------------------------
    sink.emit(&AnalysisEvent::StageStart {
        stage: Stage::EntropyAnalysis,
    });
    let (section_entropy, entropy_indicators) = traced(
        sink,
        Stage::EntropyAnalysis,
        "calculate_section_entropy()",
        || entropy_stage(&buf, &pe, opts.include_sections),
    );
    indicators.extend(entropy_indicators);
    if !section_entropy.is_empty() {
        let hottest = section_entropy
            .iter()
            .max_by(|a, b| a.entropy.total_cmp(&b.entropy))
            .map(|s| format!("{} = {:.2}", s.name, s.entropy))
            .unwrap_or_default();
        sink.emit(&AnalysisEvent::Notice {
            level: Level::Info,
            message: format!(
                "entropy calculated for {} sections (highest: {hottest})",
                section_entropy.len()
            ),
        });
    } else {
        sink.emit(&AnalysisEvent::Notice {
            level: Level::Info,
            message: "entropy skipped (enable with --sections)".into(),
        });
    }
    sink.emit(&AnalysisEvent::StageEnd {
        stage: Stage::EntropyAnalysis,
    });

    // --- Stage 6: STRUCTURAL ANOMALY ANALYSIS --------------------------
    sink.emit(&AnalysisEvent::StageStart {
        stage: Stage::StructuralAnomaly,
    });
    let (anomalies, anomaly_indicators) = traced(
        sink,
        Stage::StructuralAnomaly,
        "detect_anomalies()",
        || anomalies_stage(&pe, &buf),
    );
    indicators.extend(anomaly_indicators);
    sink.emit(&AnalysisEvent::Notice {
        level: if anomalies.is_empty() {
            Level::Info
        } else {
            Level::Warn
        },
        message: if anomalies.is_empty() {
            "no structural anomalies".into()
        } else {
            format!("{} structural anomaly/anomalies", anomalies.len())
        },
    });
    sink.emit(&AnalysisEvent::StageEnd {
        stage: Stage::StructuralAnomaly,
    });

    // --- Stage 7: INDICATOR CORRELATION --------------------------------
    sink.emit(&AnalysisEvent::StageStart {
        stage: Stage::IndicatorCorrelation,
    });
    traced(
        sink,
        Stage::IndicatorCorrelation,
        "correlate_indicators()",
        || correlate_indicators(&mut indicators, &imports),
    );
    sink.emit(&AnalysisEvent::Notice {
        level: Level::Info,
        message: format!("{} finding(s) generated", indicators.len()),
    });
    sink.emit(&AnalysisEvent::StageEnd {
        stage: Stage::IndicatorCorrelation,
    });

    // --- Stage 8: REPORT GENERATION ------------------------------------
    sink.emit(&AnalysisEvent::StageStart {
        stage: Stage::ReportGeneration,
    });
    // The report keeps the full extraction (capped only by
    // MAX_STRINGS_IN_REPORT for memory safety); DISPLAY bounding is the
    // loader's job, not the report's (trace doc §8: "hasil ekstraksi
    // lengkap sebaiknya tetap tersedia untuk audit atau ekspor").
    let report = AnalysisReport {
        indicators,
        section_entropy,
        imports,
        strings: string_samples,
        anomalies,
    };
    let _ = total_strings;
    sink.emit(&AnalysisEvent::Notice {
        level: Level::Info,
        message: "report assembled".into(),
    });
    sink.emit(&AnalysisEvent::StageEnd {
        stage: Stage::ReportGeneration,
    });

    Ok(report)
}

/// Backwards-compatible entry: run the pipeline with a null sink (no
/// events, no timing) and render the chosen format.
pub fn run(
    path: &Path,
    format: OutputFormat,
    output: Option<&Path>,
    include_sections: bool,
) -> Result<(), String> {
    run_with_options(
        path,
        format,
        output,
        &AnalyzeOptions {
            include_sections,
            ..AnalyzeOptions::default()
        },
        &mut crate::loader::NullSink,
    )
}

/// Full entry used by the CLI: pipeline + string views + rendering.
pub fn run_with_options(
    path: &Path,
    format: OutputFormat,
    output: Option<&Path>,
    opts: &AnalyzeOptions,
    sink: &mut dyn EventSink,
) -> Result<(), String> {
    let report = analyze_with_events(path, opts, sink)?;

    // String inspection views (trace doc §8). When a console sink already
    // renders StringFound events (verbose/trace + --show-strings), skip the
    // view to avoid double output; --interesting-strings always uses the
    // view because the sink does not filter categories.
    if opts.interesting_strings || (opts.show_strings && !sink.wants_strings()) {
        let extracted = extract_all_view(path)?;
        let color = std::io::stdout().is_terminal();
        let view = if opts.show_strings {
            crate::loader::strings_view::render_all(&extracted, opts.max_strings, color)
        } else {
            crate::loader::strings_view::render_interesting(&extracted, opts.max_strings, color)
        };
        print!("{view}");
    }

    let pe = PeFile::parse(&std::fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| format!("parse failed: {e}"))?;
    let buf = std::fs::read(path).map_err(|e| e.to_string())?;
    let full = reporting::build(
        &path.display().to_string(),
        &buf,
        &pe,
        sha256_hex(&buf),
        opts.include_sections,
    );
    // Prefer the pipeline's correlated findings over a second analysis.
    let mut full = full;
    full.analysis = report;

    match output {
        Some(out_path) => {
            let mut file = std::fs::File::create(out_path)
                .map_err(|e| format!("{}: {e}", out_path.display()))?;
            reporting::render(&full, format, &mut file)
                .map_err(|e| format!("write failed: {e}"))?;
            eprintln!("report written to {}", out_path.display());
        }
        None => {
            let stdout = std::io::stdout();
            let mut lock = stdout.lock();
            reporting::render(&full, format, &mut lock)
                .map_err(|e| format!("write failed: {e}"))?;
        }
    }
    Ok(())
}

fn extract_all_view(path: &Path) -> Result<Vec<crate::analysis::strings::ExtractedString>, String> {
    let buf = read_untrusted(path)?;
    let mut all = extract_ascii(&buf, 4);
    all.extend(extract_utf16le(&buf, 4));
    all.sort_by_key(|s| s.offset);
    Ok(all)
}
