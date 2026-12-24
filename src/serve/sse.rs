//! SSE presentation of real pipeline events.
//!
//! [`ChannelSink`] implements [`EventSink`] — the same presentation seam the
//! console sink uses — and forwards each emitted [`AnalysisEvent`] to the
//! job's buffer as a serializable wire event. Nothing here influences the
//! analyzer (loader/sink.rs contract: sinks observe, never influence).

use crate::loader::event::{AnalysisEvent, Level};
use crate::loader::sink::EventSink;
use crate::serve::jobs::Job;
use serde::Serialize;

/// One pipeline event as seen by the browser. This is a *view* of
/// [`AnalysisEvent`], not new information: names/categories come from the
/// engine's own [`crate::loader::event::Stage`] vocabulary.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WireEvent {
    StageStart {
        index: usize,
        name: &'static str,
        category: &'static str,
    },
    StageEnd {
        index: usize,
        name: &'static str,
    },
    Notice {
        level: &'static str,
        message: String,
    },
}

impl WireEvent {
    /// Map a pipeline event to its wire form. `Function*`/`StringFound`
    /// events are presentation detail for the console trace only — the
    /// dashboard timeline runs on stages + notices.
    pub fn from_analysis(event: &AnalysisEvent) -> Option<Self> {
        match event {
            AnalysisEvent::StageStart { stage } => Some(WireEvent::StageStart {
                index: stage.index(),
                name: stage.name(),
                category: stage.category(),
            }),
            AnalysisEvent::StageEnd { stage } => Some(WireEvent::StageEnd {
                index: stage.index(),
                name: stage.name(),
            }),
            AnalysisEvent::Notice { level, message } => Some(WireEvent::Notice {
                level: match level {
                    Level::Info => "info",
                    Level::Warn => "warn",
                },
                message: message.clone(),
            }),
            _ => None,
        }
    }

    /// SSE event name for this wire event.
    pub fn event_name(&self) -> &'static str {
        match self {
            WireEvent::StageStart { .. } | WireEvent::StageEnd { .. } => "stage",
            WireEvent::Notice { .. } => "notice",
        }
    }
}

/// Forwards pipeline events into a [`Job`] buffer (presentation only).
pub struct ChannelSink {
    job: Job,
}

impl ChannelSink {
    pub fn new(job: Job) -> Self {
        Self { job }
    }
}

impl EventSink for ChannelSink {
    // Stage + notice events are always emitted; function/string detail is
    // console-trace material and would only bloat the SSE stream.
    fn emit(&mut self, event: &AnalysisEvent) {
        if let Some(wire) = WireEvent::from_analysis(event) {
            self.job.push_event(wire);
        }
    }
}
