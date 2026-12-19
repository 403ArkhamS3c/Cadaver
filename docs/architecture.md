# Architecture

## Design goals (from the project plan)

1. **Safety first** — never execute the analyzed file; treat all input as data.
2. **Correctness** — critical components carry mechanical guarantees
   (bounds checks, properties, fuzzing), not just example-based tests.
3. **Evidence-based analysis** — report indicators with technical evidence;
   never emit a bare malware/benign label.

## Data flow

```
sample.exe (untrusted bytes)
      │
      ▼
┌──────────────────┐   read_untrusted(): 512 MiB cap, size check
│  file loading    │
└────────┬─────────┘
         ▼
┌──────────────────┐   checked_range() for EVERY offset/size
│  pe::PeFile      │   DOS → PE sig → COFF → Optional → Sections
│  (hand-rolled)   │   validate::check_structure() = fatal checks
└────────┬─────────┘
         ▼
┌──────────────────┐   8-stage pipeline, each stage emits events:
│  analysis::*     │   StageStart/FunctionStart → work → FunctionEnd/StageEnd
│  (per-stage fn)  │   entropy, imports, strings, anomalies, correlation
└────────┬─────────┘
         │ AnalysisEvent ──▶ loader::sink (Null / Console Verbose / Trace)
         ▼
┌──────────────────┐   terminal / JSON / HTML
│  reporting::*    │
└──────────────────┘
```

## Key decisions

### Analysis trace: events, not print statements

The pipeline (8 stages, per the analysis-trace spec) emits
`AnalysisEvent`s to an `EventSink`; it never prints stage text itself.
Standard, verbose, trace and quiet all run **the same pipeline** — only
the sink changes:

```
                 ┌── NullSink          → standard / quiet (no events consumed)
analyze_with_events ── ConsoleSink(Verbose) → [N/8] + [RUN] func()
                 └── ConsoleSink(Trace)     → timestamp + category + duration
```

Properties enforced by `tests/trace.rs`:

- **Truthful trace** — the 8 `StageStart`s appear in real pipeline order,
  each balanced by a `StageEnd`, no nesting.
- **Real function names** — traced names (`PeFile::parse()`,
  `parse_import_directory()`, `correlate_indicators()`, …) must exist in
  the source.
- **Timing only when asked** — `FunctionEnd.elapsed` is `Some` only when
  the sink sets `wants_timing()`; standard mode measures nothing
  (performance requirement from the spec).
- **Sink-independent results** — identical report bytes regardless of
  sink, proving presentation cannot alter analysis.
- **Bounded output** — string events truncate at `--max-strings`.

### Hand-rolled parser (no PE-parsing crate)

The plan's objective #3 is to *reduce binary-processing errors* (integer
overflow, out-of-bounds) in code we control. A hand-rolled parser lets the
bounds-checking discipline apply uniformly and keeps the auditable surface
small (~1000 lines). `goblin`/`pelite` are deliberately not used.

### All errors are `ParseError`, never a panic

`PeFile::parse(&[u8]) -> Result<PeFile, ParseError>`. The fuzz campaign's
core assertion is that no input can make the parser panic. Panics in a
security tool = denial of service or worse.

### Checked arithmetic policy

Modules that touch untrusted offsets carry:

```rust
#![deny(clippy::arithmetic_side_effects)]
```

so `+`, `-`, `%` on those values must go through `checked_*`/`saturating_*`.
`cargo clippy --all-targets` must stay at zero warnings — CI-ready.

### Deterministic built-in fuzzer

`cargo-fuzz` requires a nightly toolchain. The in-repo fuzzer
(`tests/fuzz_parser.rs`) is a xorshift-driven mutation campaign over a seed
corpus of fixtures, runnable at any iteration count:

```bash
FUZZ_ITERS=300000 cargo test --release --test fuzz_parser
```

It is deterministic — a failure is always reproducible from its seed.

### Fixtures are code, not blobs

`src/fixtures.rs` builds PE32/PE32+ images programmatically and applies
explicit mutations (`with_lfanew_beyond_eof`, `with_raw_data_beyond_eof`,
`truncated`, …). Every test case names the malformation it exercises.

## Module responsibilities

| Module | Responsibility | Guarantee |
|---|---|---|
| `pe::reader` | bounds-checked cursor | `checked_range` properties (§9) |
| `pe::headers` | header decoding | bounded by COFF-declared sizes |
| `pe::sections` | section table, RVA mapping | overflow-checked address math |
| `pe::validate` | fatal structure checks | malformed ⇒ `Err`, never silent |
| `analysis::imports` | import walker | iteration caps, RVA bounds |
| `analysis::indicators` | per-stage indicator functions | evidence-first, no verdicts |
| `loader::event` | event vocabulary | truthful: emitted at execution point |
| `loader::sink` | presentation sinks | observes only, never influences |
| `loader::strings_view` | string views | bounded, offset-preserving |
| `reporting` | renderers | escaping in HTML output |

## Integration note (process boundary removed)

The original plan used a Rust↔Rattle process boundary (stdin/stdout). With a
pure-Rust codebase the parser runs in-process: no IPC, no serialization
protocol, no wrapper trust gap. The threat-model doc records this change.
