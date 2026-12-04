use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "cargo-deps")]
#[command(about = "Analyze Rust project dependencies")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(long, short = 'f', value_enum, default_value = "human")]
    format: OutputFormat,

    #[arg(long, short = 'v')]
    verbose: bool,

    #[arg(long, short = 'w')]
    workspace: bool,

    #[arg(long, short = 'p', default_value = ".")]
    path: PathBuf,
}

#[derive(Subcommand)]
enum Commands {
    Analyze,
    Conflicts,
    Tree,
}

#[derive(ValueEnum, Clone)]
enum OutputFormat {
    Human,
    Json,
    Csv,
}
