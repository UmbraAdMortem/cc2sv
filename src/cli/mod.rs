// Module entry point for the src/cli/ folder.
// Declares cli.rs and makes it accessible within this crate.
mod cli;

// Declares config.rs as the config command handler and exposes it within the crate.
pub(crate) mod config;
pub(crate) mod examples;

// Declares workdir.rs as a private submodule.
mod workdir;

// Re-exports CLI types so other modules can use crate::cli::{Cli, Commands, ConfigOptions}.
pub(crate) use cli::{Cli, Commands, ConfigOptions, OutputFormatOptions};

// Re-exports Workdir for use by other modules in the crate.
pub(crate) use workdir::Workdir;
