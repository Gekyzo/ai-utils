use clap::{Parser, ValueEnum};
use std::{path::PathBuf, process::ExitCode};

#[derive(Clone, ValueEnum)]
enum Format {
    Yaml,
    Json,
    Text,
}
#[derive(Clone, ValueEnum)]
enum Context {
    Project,
}

/// Evidence-based directory listing for coding agents
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Directory to inspect (defaults to current directory)
    #[arg(default_value = ".")]
    path: PathBuf,
    /// Add a bounded project summary
    #[arg(long)]
    context: Option<Context>,
    /// Output format
    #[arg(long, default_value = "yaml")]
    format: Format,
    /// Maximum number of inspected entries
    #[arg(long, default_value_t = 2000)]
    max_entries: usize,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let report = auls::Scan::new(&args.path, args.max_entries)
        .and_then(|scan| scan.run(args.context.is_some()));
    match report {
        Ok(report) => {
            let output = match args.format {
                Format::Yaml => auls::value::yaml(&report.to_value()),
                Format::Json => format!("{}\n", auls::value::json(&report.to_value())),
                Format::Text => report.text(),
            };
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err((code, message)) => {
            eprintln!("auls: {message}");
            ExitCode::from(code)
        }
    }
}
