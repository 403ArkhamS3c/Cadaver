//! Trace-layer tests (project trace doc §5–§11).
//!
//! Core assertion: **truthful trace** — the events a sink observes must
//! match what the pipeline actually executed, in real order.

use cadaver::commands::analyze::{analyze_with_events, AnalyzeOptions};
use cadaver::fixtures;
use cadaver::loader::event::{AnalysisEvent, Stage, TOTAL_STAGES};
use cadaver::loader::sink::{ConsoleLevel, ConsoleSink, EventSink};

/// Sink that records every event for assertions.
#[derive(Default)]
struct RecordingSink {
    events: Vec<AnalysisEvent>,
    functions: bool,
    timing: bool,
    strings: bool,
}

impl RecordingSink {
    fn with_functions() -> Self {
        Self {
            functions: true,
            ..Self::default()
        }
    }

    fn stage_starts(&self) -> Vec<Stage> {
        self.events
            .iter()
            .filter_map(|e| match e {
                AnalysisEvent::StageStart { stage } => Some(*stage),
                _ => None,
            })
            .collect()
    }

    fn function_names(&self) -> Vec<&'static str> {
        self.events
            .iter()
            .filter_map(|e| match e {
                AnalysisEvent::FunctionStart { function, .. } => Some(*function),
                _ => None,
            })
            .collect()
    }
}

impl EventSink for RecordingSink {
    fn wants_functions(&self) -> bool {
        self.functions
    }
    fn wants_timing(&self) -> bool {
        self.timing
    }
    fn wants_strings(&self) -> bool {
        self.strings
    }
    fn emit(&mut self, event: &AnalysisEvent) {
        self.events.push(event.clone());
    }
}

/// Write a valid fixture to a temp file and run the pipeline over it.
fn with_fixture<R>(pe: Vec<u8>, f: impl FnOnce(&std::path::Path) -> R) -> R {
    let dir = std::env::temp_dir().join(format!(
        "cadaver-trace-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("sample.exe");
    std::fs::write(&path, &pe).unwrap();
    let out = f(&path);
    let _ = std::fs::remove_dir_all(&dir);
    out
}

#[test]
fn emits_all_8_stages_in_order() {
    let opts = AnalyzeOptions::default();
    with_fixture(fixtures::minimal_pe(true), |path| {
        let mut sink = RecordingSink::with_functions();
        analyze_with_events(path, &opts, &mut sink).expect("pipeline should succeed");

        let starts = sink.stage_starts();
        assert_eq!(starts.len(), TOTAL_STAGES, "expected 8 stage-start events");

        // Truthful trace: stages appear in pipeline order, once each.
        for (i, expected) in Stage::ALL.iter().enumerate() {
            assert_eq!(
                starts[i], *expected,
                "stage {} emitted out of order",
                i + 1
            );
        }

        // Every StageStart must have a matching StageEnd.
        let ends = sink
            .events
            .iter()
            .filter(|e| matches!(e, AnalysisEvent::StageEnd { .. }))
            .count();
        assert_eq!(ends, TOTAL_STAGES, "every stage must close");
    });
}

#[test]
fn stage_start_and_end_are_balanced_per_stage() {
    let opts = AnalyzeOptions::default();
    with_fixture(fixtures::minimal_pe(false), |path| {
        let mut sink = RecordingSink::with_functions();
        analyze_with_events(path, &opts, &mut sink).unwrap();

        // Walk events; depth of open stages must never exceed 1 and end at 0.
        let mut open: Vec<Stage> = Vec::new();
        for ev in &sink.events {
            match ev {
                AnalysisEvent::StageStart { stage } => {
                    assert!(
                        open.is_empty(),
                        "nested stage start: {:?} while {:?} open",
                        stage,
                        open.last()
                    );
                    open.push(*stage);
                }
                AnalysisEvent::StageEnd { stage } => {
                    let got = open.pop();
                    assert_eq!(got, Some(*stage), "stage end mismatch");
                }
                _ => {}
            }
        }
        assert!(open.is_empty(), "unclosed stages: {open:?}");
    });
}

#[test]
fn traced_functions_are_real_source_functions() {
    let opts = AnalyzeOptions::default();
    with_fixture(fixtures::minimal_pe(true), |path| {
        let mut sink = RecordingSink::with_functions();
        analyze_with_events(path, &opts, &mut sink).unwrap();

        let names = sink.function_names();
        // These names must exist in the source (trace doc §6: "nama final
        // harus mengikuti fungsi yang benar-benar ada di source code").
        let real = [
            "read_untrusted()",
            "calculate_sha256()",
            "PeFile::parse()",
            "parse_import_directory()",
            "extract_ascii_strings()",
            "extract_utf16_strings()",
            "calculate_section_entropy()",
            "detect_anomalies()",
            "correlate_indicators()",
        ];
        for expected in real {
            assert!(
                names.contains(&expected),
                "expected function {expected} in trace, got {names:?}"
            );
        }
    });
}

#[test]
fn null_sink_receives_no_function_or_string_events() {
    // Standard mode: NullSink wants nothing — pipeline must not emit
    // function/string events to it (performance, trace doc §11.7).
    let opts = AnalyzeOptions {
        show_strings: true,
        ..AnalyzeOptions::default()
    };
    with_fixture(fixtures::minimal_pe(true), |path| {
        let mut sink = RecordingSink::default(); // all wants_* = false
        analyze_with_events(path, &opts, &mut sink).unwrap();
        assert!(
            sink.function_names().is_empty(),
            "no function events without wants_functions"
        );
        assert!(
            !sink
                .events
                .iter()
                .any(|e| matches!(e, AnalysisEvent::StringFound { .. })),
            "no string events without wants_strings"
        );
        // Stage events still flow (they are cheap and always truthful).
        assert_eq!(sink.stage_starts().len(), TOTAL_STAGES);
    });
}

#[test]
fn timing_only_when_requested() {
    let opts = AnalyzeOptions::default();
    with_fixture(fixtures::minimal_pe(true), |path| {
        // Without timing: all FunctionEnd elapsed == None.
        let mut plain = RecordingSink::with_functions();
        analyze_with_events(path, &opts, &mut plain).unwrap();
        let has_timing = plain.events.iter().any(|e| match e {
            AnalysisEvent::FunctionEnd { elapsed, .. } => elapsed.is_some(),
            _ => false,
        });
        assert!(!has_timing, "timing must be off when sink does not want it");

        // With timing: at least one measured duration.
        let mut timed = RecordingSink {
            functions: true,
            timing: true,
            ..RecordingSink::default()
        };
        analyze_with_events(path, &opts, &mut timed).unwrap();
        let measured = timed
            .events
            .iter()
            .filter(|e| matches!(e, AnalysisEvent::FunctionEnd { elapsed: Some(_), .. }))
            .count();
        assert!(measured > 0, "timing requested but nothing measured");
    });
}

#[test]
fn string_events_flow_when_wanted() {
    let opts = AnalyzeOptions::default();
    with_fixture(fixtures::minimal_pe(true), |path| {
        let mut sink = RecordingSink {
            strings: true,
            ..RecordingSink::default()
        };
        analyze_with_events(path, &opts, &mut sink).unwrap();
        let count = sink
            .events
            .iter()
            .filter(|e| matches!(e, AnalysisEvent::StringFound { .. }))
            .count();
        // The fixture contains "This program cannot be run in DOS mode".
        assert!(count > 0, "expected string events, got none");
    });
}

/// Console rendering helper: capture a sink's output as a String.
fn render_console(
    level: ConsoleLevel,
    color: bool,
    show_strings: bool,
    max_strings: usize,
    run: impl FnOnce(&mut dyn EventSink),
) -> String {
    let mut out: Vec<u8> = Vec::new();
    {
        let mut sink = ConsoleSink::new(&mut out, level, color, show_strings, max_strings);
        run(&mut sink);
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[test]
fn console_verbose_shows_stage_headers() {
    let text = render_console(ConsoleLevel::Verbose, false, false, 200, |sink| {
        sink.emit(&AnalysisEvent::StageStart {
            stage: Stage::PeStructure,
        });
        sink.emit(&AnalysisEvent::FunctionStart {
            stage: Stage::PeStructure,
            function: "PeFile::parse()",
        });
        sink.emit(&AnalysisEvent::Notice {
            level: cadaver::loader::Level::Info,
            message: "PE32+ detected".into(),
        });
        sink.emit(&AnalysisEvent::StageEnd {
            stage: Stage::PeStructure,
        });
    });
    assert!(text.contains("[1/8]") || text.contains("[2/8]"), "stage index");
    assert!(text.contains("PE STRUCTURE ANALYSIS"));
    assert!(text.contains("[RUN] PeFile::parse()"));
    assert!(text.contains("[OK] PE32+ detected"));
}

#[test]
fn console_trace_shows_timestamps_and_timing() {
    let text = render_console(ConsoleLevel::Trace, false, false, 200, |sink| {
        sink.emit(&AnalysisEvent::StageStart {
            stage: Stage::ImportAnalysis,
        });
        sink.emit(&AnalysisEvent::FunctionStart {
            stage: Stage::ImportAnalysis,
            function: "parse_import_directory()",
        });
        sink.emit(&AnalysisEvent::FunctionEnd {
            stage: Stage::ImportAnalysis,
            function: "parse_import_directory()",
            elapsed: Some(std::time::Duration::from_micros(1234)),
        });
    });
    assert!(text.contains("[IMPORT]"), "module category");
    assert!(text.contains("[+"), "timestamp");
    assert!(text.contains("parse_import_directory()"));
    assert!(text.contains("1.23 ms") || text.contains("1234"), "duration shown");
}

#[test]
fn no_color_output_has_no_ansi_escapes() {
    let text = render_console(ConsoleLevel::Verbose, false, false, 200, |sink| {
        sink.emit(&AnalysisEvent::Notice {
            level: cadaver::loader::Level::Warn,
            message: "notable API".into(),
        });
    });
    assert!(
        !text.contains('\u{1b}'),
        "no-color output must be ANSI-free, got: {text:?}"
    );
    assert!(text.contains("[WARN]"));
}

#[test]
fn color_output_contains_ansi() {
    let text = render_console(ConsoleLevel::Verbose, true, false, 200, |sink| {
        sink.emit(&AnalysisEvent::Notice {
            level: cadaver::loader::Level::Info,
            message: "ok".into(),
        });
    });
    assert!(text.contains('\u{1b}'), "color mode should emit ANSI");
}

#[test]
fn string_output_is_bounded() {
    // 5000 StringFound events with max 10 → output must stop early.
    let text = render_console(ConsoleLevel::Verbose, false, true, 10, |sink| {
        for i in 0..5000 {
            sink.emit(&AnalysisEvent::StringFound {
                encoding: "ASCII",
                offset: i,
                value: "AAAA".into(),
            });
        }
    });
    let lines = text.lines().count();
    assert!(lines < 40, "bounded output, got {lines} lines");
    assert!(text.contains("truncated"));
}

#[test]
fn quiet_and_verbose_are_clap_exclusive() {
    // CLI-level guard (trace doc §3): flags must conflict.
    use clap::CommandFactory;
    let cmd = cadaver::cli::Cli::command();
    let err = cmd
        .clone()
        .try_get_matches_from([
            "cadaver",
            "analyze",
            "x.exe",
            "--verbose",
            "--quiet",
        ])
        .unwrap_err();
    assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);

    let err = cmd
        .try_get_matches_from(["cadaver", "analyze", "x.exe", "--verbose", "--trace"])
        .unwrap_err();
    assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
}

#[test]
fn trace_does_not_change_analysis_results() {
    // Same pipeline, different sinks → identical reports (trace doc §10:
    // all modes use the same analysis pipeline).
    let opts = AnalyzeOptions::default();
    with_fixture(fixtures::minimal_pe(true), |path| {
        let mut null = RecordingSink::default();
        let a = analyze_with_events(path, &opts, &mut null).unwrap();

        let mut verbose = RecordingSink::with_functions();
        let b = analyze_with_events(path, &opts, &mut verbose).unwrap();

        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap(),
            "report must not depend on the sink"
        );
    });
}
