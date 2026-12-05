// Module entry point for the src/config/ folder.
// Declares collections.rs and makes it accessible within this crate.
pub(crate) mod collection;

// Declares config.rs as a private submodule.
mod config;

// Re-exports Config so sibling code can use crate::config::Config without naming the inner config module.
pub(crate) use config::{Config, VersionStrategy};
