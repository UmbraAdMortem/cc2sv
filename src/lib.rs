//! Conventional Commits to Semantic Versioning library
//!
//! Provides a simple interface which parses CLI arguments, calculates the current semantic version of a provided directory by analysing its converional commit history and can also generate the corresponding changelog.
//!

// #![warn(missing_docs)]
#![deny(missing_docs)]

mod cli;
mod config_collection;
mod workdir;

use crate::cli::{Cli, Commands, ConfigOptions};
use crate::config_collection::ConfigCollection;
use crate::workdir::Workdir;
use anyhow::Result;
use clap::Parser;
use clap::error::ErrorKind;

/// Public intervate of the `ccsv` libreary package
pub struct CCSV {
    args: Vec<String>,
    workdir: Workdir,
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
            workdir: Workdir::new(),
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

        self.workdir.push_cd(&cli.workdir, cli.debug)?;

        match &cli.command {
            Some(Commands::Config(options)) => self.config(options)?,
            Some(Commands::Version { .. } | Commands::Log | Commands::Validate { .. }) => {
                // TODO: implement version subcommand
                // TODO: implement log subcommand
                // TODO: implement validate subcommand
                return Err(anyhow::anyhow!("Feature has not been implemented yet"));
            }
            None => {}
        }

        self.workdir.pop_cd(cli.debug)?;
        Ok(())
    }

    fn config(&self, _options: &ConfigOptions) -> Result<()> {
        let config = ConfigCollection::new();

        let serialized = toml::to_string_pretty(&config)?;
        println!("{serialized}");
        Ok(())
    }
}
