use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
// #[command(version, about, long_about = None)]
pub struct Cli {
    /// Directory whose repository history should be analyzed
    #[arg(value_name = "WORKDIR", required = true)]
    pub workdir: PathBuf,
}
