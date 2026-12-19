//! Analysis events — the vocabulary the analyzer uses to report progress.
//!
//! The analyzer EMITS events; it never prints. Presentation lives in
//! [`crate::loader::sink`] (project trace doc §10: separation of concerns).

use std::time::Duration;

/// Total number of pipeline stages (project trace doc §5).
pub const TOTAL_STAGES: usize = 8;

/// One of the 8 pipeline stages (trace doc §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    FileIdentification,
    PeStructure,
    ImportAnalysis,
    StringAnalysis,
    EntropyAnalysis,
    StructuralAnomaly,
    IndicatorCorrelation,
    ReportGeneration,
}

impl Stage {
    pub const ALL: [Stage; TOTAL_STAGES] = [
        Stage::FileIdentification,
        Stage::PeStructure,
        Stage::ImportAnalysis,
        Stage::StringAnalysis,
        Stage::EntropyAnalysis,
        Stage::StructuralAnomaly,
        Stage::IndicatorCorrelation,
        Stage::ReportGeneration,
    ];

    /// 1-based index, for `[N/8]` display.
    pub fn index(self) -> usize {
        Stage::ALL.iter().position(|s| *s == self).unwrap_or(0) + 1
    }

    pub fn name(self) -> &'static str {
        match self {
            Stage::FileIdentification => "FILE IDENTIFICATION",
            Stage::PeStructure => "PE STRUCTURE ANALYSIS",
            Stage::ImportAnalysis => "IMPORT ANALYSIS",
            Stage::StringAnalysis => "STRING ANALYSIS",
            Stage::EntropyAnalysis => "ENTROPY ANALYSIS",
            Stage::StructuralAnomaly => "STRUCTURAL ANOMALY ANALYSIS",
            Stage::IndicatorCorrelation => "INDICATOR CORRELATION",
            Stage::ReportGeneration => "REPORT GENERATION",
        }
    }

    /// Module category, used by the trace view (`[PARSER]`, `[IMPORT]`, …).
    pub fn category(self) -> &'static str {
        match self {
            Stage::FileIdentification => "FILE",
            Stage::PeStructure => "PARSER",
            Stage::ImportAnalysis => "IMPORT",
            Stage::StringAnalysis => "STRINGS",
            Stage::EntropyAnalysis => "ENTROPY",
            Stage::StructuralAnomaly => "PARSER",
            Stage::IndicatorCorrelation => "DETECTION",
            Stage::ReportGeneration => "REPORT",
        }
    }
}

/// Severity of a free-form notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
}

/// An event emitted during analysis.
///
/// Trace doc §11.2 (truthful trace): every event corresponds to work that
/// actually ran — the pipeline emits them at the point of execution, never
/// as decoration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnalysisEvent {
    /// A pipeline stage begins.
    StageStart { stage: Stage },
    /// A pipeline stage finished successfully.
    StageEnd { stage: Stage },
    /// An internal function is entered. Only emitted when the sink wants
    /// function-level detail (verbose/trace).
    FunctionStart {
        stage: Stage,
        function: &'static str,
    },
    /// An internal function returned; `elapsed` is measured only when the
    /// sink requested timing (trace doc §11.7: no overhead when disabled).
    FunctionEnd {
        stage: Stage,
        function: &'static str,
        elapsed: Option<Duration>,
    },
    /// Informational note within a stage (e.g. "PE32+ detected").
    Notice { level: Level, message: String },
    /// An extracted string (offset preserved, trace doc §8).
    StringFound {
        encoding: &'static str,
        offset: usize,
        value: String,
    },
}
