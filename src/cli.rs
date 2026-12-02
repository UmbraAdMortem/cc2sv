use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    version,
    about = "\x1b[1;4mcc2sv - Conventional Commits To Semantic Versions\x1b[0m

A language agnostic CLI tool written in rust for generating semantic versions
and change-logs by parsing conventional commits",
    long_about = "\x1b[1;4mcc2sv - Conventional Commits To Semantic Versions\x1b[0m

A language agnostic CLI tool written in rust for generating semantic versions
and change-logs by parsing conventional commits

\x1b[1;4mConfiguration guide\x1b[0m


\x1b[1;4mChangelog of cc2sv\x1b[0m


\x1b[1;4mDependnecies of cc2sv\x1b[0m

"
)]
pub(crate) struct Cli {
    /// Directory whose repository history should be analyzed
    #[arg(value_name = "WORKDIR", required = true)]
    pub(crate) workdir: PathBuf,

    /// Enable debug output
    #[arg(short, long)]
    pub(crate) debug: bool,

    /// Path to a configuration file
    #[arg(long, value_name = "PATH")]
    pub(crate) config: Option<PathBuf>,

    #[command(subcommand)]
    pub(crate) command: Option<Commands>,
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    Version,
    Log,
    Config,
    Validate,
}
