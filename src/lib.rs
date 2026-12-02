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
    workdir_stack: Vec<PathBuf>,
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
            workdir_stack: Vec::new(),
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

        self.push_workdir_change(&cli.workdir, cli.debug)?;

        // TODO: handle cli

        self.pop_workdir_change(cli.debug)?;
        Ok(())
    }

    fn push_workdir_change(&mut self, change_dir: &PathBuf, debug: bool) -> Result<()> {
        if !change_dir.exists() {
            let absolute_workdir = std::path::absolute(change_dir)?;
            return Err(anyhow::anyhow!(
                "Workdir does not exist: {}",
                absolute_workdir.display()
            ));
        }

        let current_workdir = std::env::current_dir()?;
        std::env::set_current_dir(change_dir)?;
        self.workdir_stack.push(current_workdir);
        if debug {
            println!(
                "Working directory changed to {}",
                std::env::current_dir()?.display()
            );
        }
        Ok(())
    }

    fn pop_workdir_change(&mut self, debug: bool) -> Result<()> {
        let return_dir = self
            .workdir_stack
            .last()
            .ok_or_else(|| anyhow::anyhow!("No working directory available to restore"))?;

        std::env::set_current_dir(return_dir)?;
        self.workdir_stack.pop();
        if debug {
            println!(
                "Working directory changed to {}",
                std::env::current_dir()?.display()
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::CCSV;
    use std::path::PathBuf;

    #[test]
    fn test_push_workdir_successfully() {
        let initial_dir = std::env::current_dir().unwrap();
        let change_dir = std::env::temp_dir().canonicalize().unwrap();

        let mut ccsv = CCSV::new(Vec::new());

        assert!(ccsv.push_workdir_change(&change_dir, false).is_ok());

        assert_eq!(std::env::current_dir().unwrap(), change_dir);

        assert!(std::env::set_current_dir(initial_dir).is_ok());
    }

    #[test]
    fn test_push_workdir_with_not_existing_dir() {
        let initial_dir = std::env::current_dir().unwrap();
        let change_dir = PathBuf::from("tmp");

        let mut ccsv = CCSV::new(Vec::new());

        assert!(ccsv.push_workdir_change(&change_dir, false).is_err());

        assert_eq!(std::env::current_dir().unwrap(), initial_dir);

        assert!(std::env::set_current_dir(initial_dir).is_ok());
    }

    #[test]
    fn test_pop_workdir_on_empty_stack() {
        let initial_dir = std::env::current_dir().unwrap();

        let mut ccsv = CCSV::new(Vec::new());

        assert!(ccsv.pop_workdir_change(false).is_err());

        assert!(std::env::set_current_dir(initial_dir).is_ok());
    }

    #[test]
    fn test_pop_workdir_successfully() {
        let initial_dir = std::env::current_dir().unwrap();
        let change_dir = std::env::temp_dir().canonicalize().unwrap();

        let mut ccsv = CCSV::new(Vec::new());
        assert!(ccsv.push_workdir_change(&change_dir, false).is_ok());

        assert!(ccsv.pop_workdir_change(false).is_ok());

        assert_eq!(std::env::current_dir().unwrap(), initial_dir);

        assert!(std::env::set_current_dir(initial_dir).is_ok());
    }
}
