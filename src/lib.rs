//! Conventional Commits to Semantic Versioning library
//!
//! Provides a simple interface which parses CLI arguments, calculates the current semantic version of a provided directory by analysing its converional commit history and can also generate the corresponding changelog.
//!

// #![warn(missing_docs)]
#![deny(missing_docs)]

use crate::cli::Cli;
use anyhow::Result;
use clap::Parser;
use clap::error::ErrorKind;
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
        let cli = match Cli::try_parse_from(self.args.iter()) {
            Ok(cli) => cli,
            Err(error) => {
                let display_only = matches!(
                    error.kind(),
                    ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
                );
                if display_only {
                    let _ = error.print();
                    return Ok(());
                } else {
                    return Err(error.into());
                }
            }
        };

        if !cli.workdir.exists() {
            let absolute_workdir = std::path::absolute(&cli.workdir)?;
            return Err(anyhow::anyhow!(
                "Workdir does not exist: {}",
                absolute_workdir.display()
            ));
        }
        std::env::set_current_dir(&cli.workdir)?;
        if cli.debug {
            println!(
                "Working directory changed to {}",
                std::env::current_dir()?.display()
            );
        }

        // TODO: handle cli

        std::env::set_current_dir(&self.initial_workdir)?;
        if cli.debug {
            println!(
                "Working directory changed to {}",
                std::env::current_dir()?.display()
            );
        }
        Ok(())
    }
}
