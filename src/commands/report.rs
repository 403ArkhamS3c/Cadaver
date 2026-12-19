//! `cadaver report` — generate a report in the requested format
//! (re-analyzes the file and renders in the chosen format).

pub fn run(
    path: &std::path::Path,
    format: crate::cli::OutputFormat,
    output: Option<&std::path::Path>,
) -> Result<(), String> {
    crate::commands::analyze::run(path, format, output, true)
}
