//! Conventional Commits to Semantic Versioning library
//!
//! Provides a simple interface which parses CLI arguments, calculates the current semantic version of a provided directory by analysing its converional commit history and can also generate the corresponding changelog.
//!

// #![warn(missing_docs)]
#![deny(missing_docs)]

use crate::cli::Cli;
use anyhow::Result;
use clap::{CommandFactory, Parser};
use std::path::PathBuf;

mod cli;

/// Public intervate of the `ccsv` libreary package
pub struct CCSV {
    args: Vec<String>,
    initial_workdir: PathBuf,
}

impl CCSV {
    /// Creates a new instance of the `CCSV` interface
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use ccsv::CCSV;
    /// fn main() {
    ///     CCSV::new(std::env::args().collect()).run();
    /// }
    /// ```
    pub fn new(args: Vec<String>) -> Self {
        CCSV {
            args,
            initial_workdir: std::env::current_dir().unwrap_or_default(),
        }
    }

    /// Runs `ccsv`'s functionality according to CLI arguments and configuration
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use ccsv::CCSV;
    /// fn main() {
    ///     CCSV::new(std::env::args().collect()).run();
    /// }
    /// ```
    pub fn run(&mut self) -> Result<()> {
        // https://docs.rs/clap_builder/4.6.7/src/clap_builder/derive.rs.html#52-55
        let cli = Cli::try_parse_from(self.args.iter()).inspect_err(|e| {
            // https://docs.rs/clap_builder/4.6.7/src/clap_builder/error/mod.rs.html#245
            let _ = e.print();
        });

        if self.args.len() <= 1 {
            eprintln!("{}", Cli::command().render_help().to_string());
        }

        let cli = cli?;
        if !cli.workdir.exists() {
            let absolute_workdir = std::path::absolute(&cli.workdir)?;
            return Err(anyhow::anyhow!(
                "Workdir does not exist: {}",
                absolute_workdir.display()
            ));
        }
        std::env::set_current_dir(&cli.workdir)?;
        println!(
            "Working directory changed to {}",
            std::env::current_dir()?.display()
        );
        std::env::set_current_dir(&self.initial_workdir)?;
        println!(
            "Working directory changed to {}",
            std::env::current_dir()?.display()
        );
        Ok(())
    }
}
