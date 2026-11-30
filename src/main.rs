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
    let input = match &cli.command {
        Commands::Check { input, .. } | Commands::Smt { input, .. } | Commands::Info { input } => input,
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
