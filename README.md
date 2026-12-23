# Cadaver

**Formally-inspired static malware analysis engine for Windows PE executables in pure Rust.**

Cadaver inspects and analyzes Windows PE32/PE32+ files **without executing them**.
Input files are treated as untrusted data at every stage: the parser is built around a
bounds-checked reader, guarded by checked arithmetic, property tests and a mutation
fuzzer.

> **This is a research/learning tool, not an antivirus.** Indicators are evidence,
> never a verdict. See [docs/limitations.md](docs/limitations.md).

## Commands

| Command | Description |
|---|---|
| `cadaver analyze <file>` | Parse PE + static indicators + report |
| `cadaver inspect <file>` | Show PE structure (headers, directories, sections) |
| `cadaver hash <file>` | SHA-256 (+ partial digests for large files) |
| `cadaver verify` | Self-check: parser vs known-good/known-bad fixtures |
| `cadaver report <file>` | Generate a report (terminal/json/html) |
| `cadaver benchmark <file>` | Measure parse + analysis throughput |

### Display modes (analysis trace)

The same 8-stage pipeline runs in every mode only the presentation
differs (see [docs/architecture.md](docs/architecture.md#analysis-trace)):

| Mode | Flags | Shows |
|---|---|---|
| Standard | *(default)* | final report only |
| Verbose | `--verbose` | `[N/8]` stage headers, `[RUN] func()`, `[OK]`/`[WARN]` |
| Trace | `--trace` | timestamps, module categories, per-function durations |
| Quiet | `--quiet` | report only, no stage lines |

String inspection:

| Flag | Shows |
|---|---|
| `--show-strings` | every extracted string with its file offset |
| `--interesting-strings` | only URL / IP / path / registry / pe_ref / tooling matches, grouped |
| `--max-strings <N>` | bound displayed strings (default 200) |

Other: `--no-color` (ANSI-free output), `--log <level>` (diagnostic log level).

### Examples

```bash
# Inspect the PE structure
cadaver inspect sample.exe

# Verbose analysis: see each stage and function as it runs
cadaver analyze sample.exe --verbose --sections

# Diagnostic trace with per-function timings
cadaver analyze sample.exe --trace

# Extracted strings with offsets (bounded)
cadaver analyze sample.exe --show-strings --max-strings 100

# Only interesting strings (URLs, IPs, paths, registry keys…)
cadaver analyze sample.exe --interesting-strings

# JSON report to a file, minimal console output
cadaver analyze sample.exe --format json -o report.json --quiet

# HTML report
cadaver analyze sample.exe --format html -o report.html

# Parser self-check (17 cases)
cadaver verify

# Benchmark parse throughput
cadaver benchmark sample.exe --iterations 5000
```

## Build & test

```bash
cargo build --release
cargo test --release          # unit + integration + property + fuzz + trace tests
cargo clippy --all-targets    # must be warning-free
```

Fuzzing is deterministic and built in (no nightly toolchain required):

```bash
FUZZ_ITERS=300000 cargo test --release --test fuzz_parser
```

## Website

The marketing/landing page lives in [`site/`](site/) — Vite + React + TypeScript +
Tailwind v4, fully self-contained (bundled fonts, no CDN, works offline):

```bash
cd site
npm install
npm run dev       # local dev server
npm run build     # production build → site/dist/
npm run preview   # serve the production build
```

The visual dashboard referenced by the landing page is not built yet; its cards
are marked "Coming Soon" and no analysis is simulated in the browser.

## Safety & correctness approach

This project replaced the original Rattle/AnTT formal-verification plan with a
Rust-native assurance stack (see [docs/formal-verification.md](docs/formal-verification.md)):

1. **Bounds-checked reader** — every read validates `[offset, offset+size)` first
   (`src/pe/reader.rs::checked_range`, Experiment 001 from the plan).
2. **Checked arithmetic** — `#![deny(clippy::arithmetic_side_effects)]` in all
   parser modules; no unchecked `+`/`-`/`%` on untrusted-derived values.
3. **Property-based tests** — the five properties of §9 (plan) proven by
   `proptest` over the full input space (`tests/properties.rs`).
4. **Mutation fuzzing** — 300k+ deterministic mutations of PE fixtures: the
   parser may return `Ok` or a clean `ParseError`, never panic
   (`tests/fuzz_parser.rs`).
5. **Never executes input** — files are read as bytes; no `CreateProcess`,
   no mapping as executable, no dynamic loading.

## Architecture

```
src/
├── main.rs            # CLI entry point (clap) + mode/sink selection
├── lib.rs             # library root
├── cli.rs             # command definitions
├── pe/                # hand-rolled, bounds-checked PE parser
│   ├── reader.rs      #   checked_range + Reader (Experiment 001)
│   ├── headers.rs     #   DOS/COFF/optional headers, data directories
│   ├── sections.rs    #   section table + RVA→offset mapping
│   ├── validate.rs    #   structural validation + anomaly collection
│   └── error.rs       #   ParseError (no panics, ever)
├── analysis/
│   ├── entropy.rs     #   Shannon entropy per section
│   ├── strings.rs     #   ASCII + UTF-16LE string extraction
│   ├── imports.rs     #   import directory walker (bounded)
│   └── indicators.rs  #   per-stage functions + indicator engine
├── loader/            # presentation layer (trace feature)
│   ├── event.rs       #   AnalysisEvent vocabulary + 8 stages
│   ├── sink.rs        #   EventSink trait, Null/Console sinks, timing
│   └── strings_view.rs#   --show-strings / --interesting-strings views
├── reporting/         # terminal, JSON, HTML renderers
├── commands/          # analyze, inspect, hash, verify, report, benchmark
└── fixtures.rs        # programmatic PE fixture factory (no blobs in repo)
```

Read the docs:

- [docs/architecture.md](docs/architecture.md) — components and data flow
- [docs/threat-model.md](docs/threat-model.md) — what we defend against
- [docs/formal-verification.md](docs/formal-verification.md) — the assurance story
- [docs/limitations.md](docs/limitations.md) — what this tool does NOT do

## License

MIT
