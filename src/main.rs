//! Cadaver CLI entry point.

use clap::Parser;
use cadaver::cli::{Cli, Command};
use cadaver::commands;
use cadaver::loader::{ConsoleLevel, ConsoleSink, NullSink};
use std::io::IsTerminal;
use tracing_subscriber::EnvFilter;

fn main() {
    let cli = Cli::parse();

    let filter = EnvFilter::try_new(&cli.log).unwrap_or_else(|_| EnvFilter::new("warn"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    let result = match cli.command {
        Command::Analyze {
            path,
            format,
            output,
            sections,
            verbose,
            trace,
            show_strings,
            interesting_strings,
            max_strings,
            quiet,
            no_color,
        } => {
            let opts = commands::analyze::AnalyzeOptions {
                include_sections: sections,
                show_strings,
                interesting_strings,
                max_strings,
            };

            // Mode selection (trace doc §3): standard/quiet run the same
            // pipeline with a null sink — presentation only differs.
            let stdout_tty = std::io::stdout().is_terminal();
            let color = stdout_tty && !no_color;

            if quiet || (!verbose && !trace) {
                commands::analyze::run_with_options(
                    &path,
                    format,
                    output.as_deref(),
                    &opts,
                    &mut NullSink,
                )
            } else {
                let level = if trace {
                    ConsoleLevel::Trace
                } else {
                    ConsoleLevel::Verbose
                };
                let mut sink = ConsoleSink::new(
                    std::io::stdout(),
                    level,
                    color,
                    show_strings,
                    max_strings,
                );
                commands::analyze::run_with_options(
                    &path,
                    format,
                    output.as_deref(),
                    &opts,
                    &mut sink,
                )
            }
        }
        Command::Inspect { path } => commands::inspect::run(&path),
        Command::Hash { path } => commands::hash::run(&path),
        Command::Verify => commands::verify::run(),
        Command::Report {
            path,
            format,
            output,
        } => commands::report::run(&path, format, output.as_deref()),
        Command::Benchmark {
            path,
            iterations,
        } => commands::benchmark::run(&path, iterations),
        Command::Serve {
            port,
            db,
            web_root,
        } => {
            let opts = cadaver::serve::ServeOptions {
                port,
                db_path: db.unwrap_or_else(cadaver::serve::default_db_path),
                web_root: web_root.unwrap_or_else(|| std::path::PathBuf::from("site/dist")),
            };
            let rt = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("error: cannot start runtime: {e}");
                    std::process::exit(1);
                }
            };
            rt.block_on(cadaver::serve::run(opts))
        }
    };

    if let Err(err) = result {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}
