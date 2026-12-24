![cadaver — enter the binary](cadaver_logo_nama.png)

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
| `cadaver serve` | Local web dashboard on `127.0.0.1:7331` (see below) |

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

The landing page (`site/dist/index.html`) and the dashboard
(`site/dist/dashboard.html`) share one build — see the dashboard section
below for how to run them.

## Web dashboard (`cadaver serve`)

A local web UI for the same engine — no analysis runs in the browser; the
server executes the normal pipeline and the page only renders its events.

### Quick start

```bash
cd site && npm install && npm run build && cd ..   # one-time: build the web assets
cargo run -- serve                                 # or: ./target/release/cadaver serve
# → cadaver serve → http://127.0.0.1:7331/dashboard.html
```

Open **<http://127.0.0.1:7331/dashboard.html>** in a browser, or start from
the landing page at `/` and click **Explore Dashboard** (it probes the
server first and shows the `cadaver serve` command if it is not running).
Stop the server with `Ctrl+C`.

### Using the dashboard

1. **Upload a sample** — drag a `.exe` / `.dll` / `.sys` onto the dropzone
   or click *Choose file* (max 50 MB). The file is sent to the local
   server, never executed.
2. **Watch the pipeline** — the left panel streams the real 8-stage
   analysis over SSE as it runs: file identification → PE structure →
   imports → strings → entropy → anomalies → correlation → report, plus
   engine notices (warnings appear in amber).
3. **Read the results** — the right panel renders the finished report:
   file facts (size, SHA-256, format, entry point), indicators sorted by
   severity with evidence, section-entropy bars, imported DLLs, anomalies,
   and extracted strings.
4. **Download** — the **JSON** / **HTML** buttons on the report header
   fetch the same documents `cadaver report --format json|html` produces.
5. **Browse history** — every completed run is stored in SQLite below the
   report; click any entry to reopen its report (uploads themselves are
   deleted right after analysis — only the report is kept). *Analyze
   another* resets the view for the next sample.

### Options

| Flag | Default | Description |
|---|---|---|
| `--port <N>` | `7331` | Loopback port (binds `127.0.0.1` only — never exposed) |
| `--db <path>` | `$XDG_DATA_HOME/cadaver/history.db` | SQLite history of completed analyses |
| `--web-root <path>` | `site/dist` | Built web assets (landing + dashboard) |

### How it works

- **Upload** → `POST /api/analyses` (multipart) starts the normal 8-stage
  pipeline in a background thread; the page consumes
  `GET /api/analyses/{id}/events` (SSE) to render the live timeline.
- **Report** panels are the same document `cadaver analyze --format json`
  produces — the API returns `reporting::Report` verbatim.
- **History**: `GET /api/history`, `GET /api/history/{id}`,
  `GET /api/history/{id}/report?format=json|html`.
- **Cleanup**: uploads are stored under a random name in a private temp dir
  and deleted right after analysis; responses only ever contain the original
  filename, never a server path. Samples are parsed, never executed.
- **Dev mode**: run `cadaver serve` plus `cd site && npm run dev` — the Vite
  dev server proxies `/api` to `127.0.0.1:7331`.

The landing page's "Explore Dashboard" button probes
`http://127.0.0.1:7331/api/health`; if the server is down it shows the
`cadaver serve` command instead of pretending the dashboard is available.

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
