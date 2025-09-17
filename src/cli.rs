use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "composek")]
#[command(
    about = "A command-line tool for reading and setting values in Docker Compose YAML files"
)]
#[command(
    long_about = "composek helps you work with Docker Compose files without fear of breaking them. It reads and writes values using simple path syntax while preserving file structure."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    Get {
        #[arg(help = "The path to the value (e.g., services.web.image)")]
        path: String,

        #[arg(help = "The compose file(s) to read from")]
        files: Vec<PathBuf>,

        #[arg(long, help = "Output as JSON")]
        json: bool,

        #[arg(long, help = "Output raw values without quotes or formatting")]
        raw: bool,

        #[arg(long, help = "Output as YAML (default for complex values)")]
        yaml: bool,

        #[arg(long, help = "Merge multiple files before getting value")]
        merge: bool,
    },
    Set {
        #[arg(help = "The compose file to modify")]
        file: PathBuf,

        #[arg(help = "The path to set (e.g., services.web.image)")]
        path: String,

        #[arg(help = "The value to set")]
        value: String,

        #[arg(long, help = "Don't create backup files")]
        no_backup: bool,
    },
    Merge {
        #[arg(help = "The compose files to merge")]
        files: Vec<PathBuf>,

        #[arg(short, long, help = "Output file (defaults to stdout)")]
        output: Option<PathBuf>,
    },
    Validate {
        #[arg(help = "The compose file(s) to validate")]
        files: Vec<PathBuf>,

        #[arg(long, help = "Check against Docker Compose schema")]
        strict: bool,
    },
    Template {
        #[arg(help = "The template file")]
        file: PathBuf,

        #[arg(long, help = "Template variables (KEY=value)", action = clap::ArgAction::Append)]
        var: Vec<String>,

        #[arg(short, long, help = "Output file (defaults to stdout)")]
        output: Option<PathBuf>,
    },
}
