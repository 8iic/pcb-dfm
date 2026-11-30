use clap::{Parser, Subcommand};
use dfm_rules::config::DfmConfig;
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(name = "pcb-dfm", version, about = "PCB DFM/SMT analysis scaffold")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Diagnostic CAM parsing only; no DFM/SMT analysis is run.
    Probe { input: PathBuf },
    /// Polygonize supported rectangular copper flashes only; never a DFM check.
    Polygonize { input: PathBuf },
    /// Validate the input directory and draft rule profile; analysis is not implemented.
    Check {
        input: PathBuf,
        #[arg(short, long, default_value = "rules/default.toml")]
        rules: PathBuf,
        /// Reserved for future validated reports; no report is written yet.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// SMT analysis is not implemented.
    Smt {
        input: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Board information extraction is not implemented.
    Info { input: PathBuf },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Commands::Polygonize { input } = &cli.command {
        return match dfm_gerber::copper_rect::polygonize_rect_copper(input) {
            Ok(report) => match serde_json::to_string_pretty(&report) {
                Ok(json) => { println!("{json}"); ExitCode::SUCCESS }
                Err(e) => { eprintln!("SERIALIZATION_ERROR: {e}"); ExitCode::from(3) }
            },
            Err(e) => { eprintln!("POLYGONIZE_ERROR: {e}"); ExitCode::from(3) }
        };
    }
    if let Commands::Probe { input } = &cli.command {
        return match dfm_gerber::parser::probe_directory(input) {
            Ok(probe) => match serde_json::to_string_pretty(&probe) {
                Ok(json) => { println!("{json}"); ExitCode::SUCCESS }
                Err(error) => { eprintln!("SERIALIZATION_ERROR: {error}"); ExitCode::from(3) }
            },
            Err(error) => { eprintln!("PROBE_ERROR: {error}"); ExitCode::from(3) }
        };
    }
    let input = match &cli.command {
        Commands::Check { input, .. } | Commands::Smt { input, .. } | Commands::Info { input } | Commands::Probe { input } | Commands::Polygonize { input } => input,
    };
    if !input.is_dir() {
        eprintln!("INPUT_ERROR: input must be an existing directory");
        return ExitCode::from(3);
    }
    if let Commands::Check { rules, .. } = &cli.command {
        if let Err(error) = DfmConfig::from_file(rules) {
            eprintln!("PROFILE_ERROR: {error}");
            return ExitCode::from(3);
        }
    }
    // Do not call unfinished parsers or checks. Never emit a success or empty pass report.
    // Never create or overwrite the output path at this stage.
    eprintln!("NOT_IMPLEMENTED: no analysis was executed; no report was written");
    ExitCode::from(4)
}
