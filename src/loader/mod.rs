//! Presentation layer for the analysis pipeline (trace doc §10).
//!
//! The analyzer emits [`event::AnalysisEvent`]s; sinks here observe and
//! render them. Standard, verbose, trace and quiet modes all run the SAME
//! pipeline — only the sink differs.

pub mod event;
pub mod sink;
pub mod strings_view;

pub use event::{AnalysisEvent, Level, Stage, TOTAL_STAGES};
pub use sink::{ConsoleLevel, ConsoleSink, EventSink, NullSink};
