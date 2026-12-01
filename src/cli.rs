use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version)]
pub struct Cli {
    /// Directory whose repository history should be analyzed
    #[arg(value_name = "WORKDIR", required = true)]
    pub workdir: PathBuf,
}
