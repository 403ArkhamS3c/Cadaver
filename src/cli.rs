//! CLI definition (project plan §6).

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "cadaver",
    version,
    about = "Static malware analysis engine for Windows PE executables",
    long_about = "Cadaver inspects and analyzes Windows PE32/PE32+ files \
                  WITHOUT executing them. Input files are treated as untrusted \
                  data. This is a research tool, not an antivirus."
)]
pub struct Cli {
    /// Logging level for diagnostics: error, warn, info, debug, trace
    #[arg(long, global = true, default_value = "warn", value_name = "LEVEL")]
    pub log: String,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Analyze a file: parse PE + static indicators + report
    Analyze {
        /// Path to the PE file (treated as untrusted data)
        path: std::path::PathBuf,

        /// Output format
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Terminal)]
        format: OutputFormat,

        /// Write report to this file instead of stdout
        #[arg(short, long)]
        output: Option<std::path::PathBuf>,

        /// Show section entropy and per-section details
        #[arg(long)]
        sections: bool,

        /// Show analysis stages and internal functions as they run
        #[arg(long, conflicts_with = "quiet")]
        verbose: bool,

        /// Show diagnostic events, function timings and timestamps
        #[arg(long, conflicts_with_all = ["verbose", "quiet"])]
        trace: bool,

        /// Show every extracted string with its file offset
        #[arg(long, conflicts_with = "interesting_strings")]
        show_strings: bool,

        /// Show only strings matching interesting patterns (URL, IP, path, registry…)
        #[arg(long, conflicts_with = "show_strings")]
        interesting_strings: bool,

        /// Maximum number of strings/events to display (bounded output)
        #[arg(long, default_value_t = 200)]
        max_strings: usize,

        /// Minimal output: report only, no stage/progress lines
        #[arg(long, conflicts_with_all = ["verbose", "trace"])]
        quiet: bool,

        /// Disable ANSI colours
        #[arg(long)]
        no_color: bool,
    },

    /// Display the PE structure (headers, directories, sections)
    Inspect {
        path: std::path::PathBuf,
    },

    /// Compute the file's SHA-256 (plus partial digests for large files)
    Hash {
        path: std::path::PathBuf,
    },

    /// Self-check: verify Cadaver's own components and fixtures
    Verify,

    /// Generate a report from a previous analysis (re-analyzes the file)
    Report {
        path: std::path::PathBuf,
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Html)]
        format: OutputFormat,
        #[arg(short, long)]
        output: Option<std::path::PathBuf>,
    },

    /// Benchmark parse + analysis throughput on a file
    Benchmark {
        path: std::path::PathBuf,
        /// Number of iterations
        #[arg(short, long, default_value_t = 200)]
        iterations: u32,
    },

    /// Serve the local web dashboard (binds 127.0.0.1 only)
    Serve {
        /// Port to listen on (loopback)
        #[arg(long, default_value_t = 7331)]
        port: u16,

        /// Path to the history SQLite database
        #[arg(long)]
        db: Option<std::path::PathBuf>,

        /// Directory containing the built site (site/dist)
        #[arg(long)]
        web_root: Option<std::path::PathBuf>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Terminal,
    Json,
    Html,
}
