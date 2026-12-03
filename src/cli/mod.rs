// Module entry point for the src/cli/ folder.
// Declares cli.rs and makes it accessible within this crate.
mod cli;

// Declares workdir.rs as a private submodule.
mod workdir;

// Re-exports CLI types so other modules can use crate::cli::{Cli, Commands, ConfigOptions}.
pub(crate) use cli::{Cli, Commands, ConfigOptions};
pub(crate) use workdir::Workdir;

// None of these lines are public outside the crate.
