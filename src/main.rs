use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "pcb-dfm")]
#[command(about = "PCB DFM/SMT Analysis Engine")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run full DFM analysis on Gerber files
    Check {
        /// Directory containing Gerber/Excellon files
        input: PathBuf,
        /// Rules configuration file (TOML)
        #[arg(short, long, default_value = "rules/default.toml")]
        rules: PathBuf,
        /// Output report file (JSON or SVG)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Run SMT-specific analysis
    Smt {
        /// Directory containing Gerber/Excellon files
        input: PathBuf,
        /// Output report file
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Show board information (layers, size, drill summary)
    Info {
        /// Directory containing Gerber/Excellon files
        input: PathBuf,
    },
}

fn main() {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Check { input, rules, output } => {
            println!("DFM check: {} with rules {}", input.display(), rules.display());
            if let Some(out) = output {
                println!("Output: {}", out.display());
            }
            // TODO: Wire up the full pipeline
            // 1. dfm_gerber::parser::load_from_directory(&input)
            // 2. dfm_rules::config::DfmConfig::from_file(&rules)
            // 3. dfm_rules::engine::run_all_checks(&pcb, &config)
            // 4. dfm_report::json::DfmReport { ... }
        }
        Commands::Smt { input, output } => {
            println!("SMT analysis: {}", input.display());
            if let Some(out) = output {
                println!("Output: {}", out.display());
            }
        }
        Commands::Info { input } => {
            println!("Board info: {}", input.display());
        }
    }
}
