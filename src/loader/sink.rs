//! Event sinks — presentation only. Sinks observe the analyzer; they never
//! influence it (trace doc §10, §11.5).

use crate::loader::event::{AnalysisEvent, Level, TOTAL_STAGES};
use owo_colors::OwoColorize;
use std::io::Write;
use std::time::Duration;

/// What a sink wants from the analyzer. The pipeline consults these flags
/// before doing instrumented work, so `NullSink` costs nothing extra
/// (trace doc §11.7: performance awareness).
pub trait EventSink {
    /// Should the pipeline emit `FunctionStart`/`FunctionEnd`?
    fn wants_functions(&self) -> bool {
        false
    }
    /// Should `FunctionEnd` carry a measured duration?
    fn wants_timing(&self) -> bool {
        false
    }
    /// Should the pipeline emit `StringFound` events?
    fn wants_strings(&self) -> bool {
        false
    }
    /// Deliver one event.
    fn emit(&mut self, event: &AnalysisEvent);
}

/// Sink for standard/quiet mode: observes nothing, measures nothing.
#[derive(Debug, Default, Clone, Copy)]
pub struct NullSink;

impl EventSink for NullSink {
    fn emit(&mut self, _event: &AnalysisEvent) {}
}

/// Display level of the console sink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleLevel {
    /// Stage headers + function lines (trace doc §7).
    Verbose,
    /// Timestamps, categories, durations, string events (trace doc §9).
    Trace,
}

/// Console sink rendering events to any writer (stdout by default).
///
/// Colours are enabled only when the writer is a terminal and `color` is
/// true; `--no-color` forces them off (trace doc §11.6).
pub struct ConsoleSink<W: Write> {
    out: W,
    level: ConsoleLevel,
    color: bool,
    show_strings: bool,
    /// Cap on emitted string events (bounded output, trace doc §11.3).
    max_strings: usize,
    strings_emitted: usize,
    start: std::time::Instant,
}

impl<W: Write> ConsoleSink<W> {
    pub fn new(out: W, level: ConsoleLevel, color: bool, show_strings: bool, max_strings: usize) -> Self {
        Self {
            out,
            level,
            color,
            show_strings,
            max_strings: max_strings.max(1),
            strings_emitted: 0,
            start: std::time::Instant::now(),
        }
    }

    fn paint(&self, text: &str, f: impl Fn(&str) -> String) -> String {
        if self.color {
            f(text)
        } else {
            text.to_string()
        }
    }

    fn timestamp(&self) -> String {
        let elapsed = self.start.elapsed();
        format!(
            "[+{:>6.3}s]",
            elapsed.as_secs_f64()
        )
    }

    fn writeln(&mut self, line: &str) {
        let _ = writeln!(self.out, "{line}");
    }
}

impl<W: Write> EventSink for ConsoleSink<W> {
    fn wants_functions(&self) -> bool {
        true
    }

    fn wants_timing(&self) -> bool {
        self.level == ConsoleLevel::Trace
    }

    fn wants_strings(&self) -> bool {
        self.show_strings
    }

    fn emit(&mut self, event: &AnalysisEvent) {
        match event {
            AnalysisEvent::StageStart { stage } => {
                self.writeln("");
                let head = format!(
                    "[{}/{}] {}",
                    stage.index(),
                    TOTAL_STAGES,
                    stage.name()
                );
                if self.level == ConsoleLevel::Verbose {
                    self.writeln(&self.paint(&head, |t| t.bold().to_string()));
                } else {
                    let ts = self.timestamp();
                    let line = format!("{ts} [{}] stage start: {}", stage.category(), stage.name());
                    self.writeln(&self.paint(&line, |t| t.bold().to_string()));
                }
            }
            AnalysisEvent::StageEnd { stage } => {
                if self.level == ConsoleLevel::Trace {
                    let ts = self.timestamp();
                    self.writeln(&format!(
                        "{ts} [{}] stage done: {}",
                        stage.category(),
                        stage.name()
                    ));
                }
            }
            AnalysisEvent::FunctionStart { stage, function } => match self.level {
                ConsoleLevel::Verbose => {
                    self.writeln(&format!("[RUN] {function}"));
                }
                ConsoleLevel::Trace => {
                    let ts = self.timestamp();
                    self.writeln(&format!("{ts} [{}] {function}", stage.category()));
                }
            },
            AnalysisEvent::FunctionEnd {
                stage,
                function,
                elapsed,
            } => {
                if self.level == ConsoleLevel::Trace {
                    if let Some(d) = elapsed {
                        self.writeln(&format!(
                            "  {:<38} {}  [{}]",
                            function,
                            fmt_dur(*d),
                            stage.category()
                        ));
                    }
                }
            }
            AnalysisEvent::Notice { level, message } => {
                let tag = match level {
                    Level::Info => self.paint("[OK]", |t| t.green().to_string()),
                    Level::Warn => self.paint("[WARN]", |t| t.yellow().to_string()),
                };
                let line = match self.level {
                    ConsoleLevel::Verbose => format!("{tag} {message}"),
                    ConsoleLevel::Trace => {
                        format!("{} {tag} {message}", self.timestamp())
                    }
                };
                self.writeln(&line);
            }
            AnalysisEvent::StringFound {
                encoding,
                offset,
                value,
            } => {
                if !self.show_strings {
                    return;
                }
                if self.strings_emitted >= self.max_strings {
                    if self.strings_emitted == self.max_strings {
                        self.strings_emitted += 1;
                        self.writeln(&format!(
                            "  … output truncated at {} strings (use --max-strings to raise)",
                            self.max_strings
                        ));
                    }
                    return;
                }
                self.strings_emitted += 1;
                self.writeln(&format!(
                    "[{encoding}] offset={offset:#010x}"
                ));
                self.writeln(&format!("  \"{value}\""));
            }
        }
    }
}

/// Human-friendly duration formatting for the timing table.
pub fn fmt_dur(d: Duration) -> String {
    let nanos = d.as_nanos();
    if nanos < 1_000 {
        format!("{nanos} ns")
    } else if nanos < 1_000_000 {
        format!("{:.2} µs", nanos as f64 / 1_000.0)
    } else if nanos < 1_000_000_000 {
        format!("{:.2} ms", nanos as f64 / 1_000_000.0)
    } else {
        format!("{:.3} s", d.as_secs_f64())
    }
}

/// Summary line shown after string extraction (trace doc §8).
pub fn string_summary<W: Write>(
    out: &mut W,
    ascii: usize,
    utf16: usize,
    color: bool,
) {
    let title = "== STRING EXTRACTION SUMMARY ==";
    let _ = writeln!(
        out,
        "\n{}",
        if color {
            title.bold().to_string()
        } else {
            title.to_string()
        }
    );
    let _ = writeln!(out, "  ASCII strings  : {ascii}");
    let _ = writeln!(out, "  UTF-16 strings : {utf16}");
    let _ = writeln!(out, "  Total          : {}", ascii + utf16);
}

/// Re-export for convenience.
pub use crate::loader::event::Stage as LoaderStage;

/// Helper: total stage count re-export.
pub const STAGE_COUNT: usize = TOTAL_STAGES;
