use super::examples::ExamplesCommands;
use clap::{Args, Parser, Subcommand};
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
    #[arg(value_name = "WORKDIR", default_value = ".")]
    pub(crate) workdir: PathBuf,

    /// Enable debug output
    #[arg(short, long)]
    pub(crate) debug: bool,

    /// Preview changes without modifying files
    #[arg(long)]
    pub(crate) dry_run: bool,

    /// Path to a configuration file
    #[arg(long, value_name = "PATH")]
    pub(crate) config: Option<PathBuf>,

    /// Set a configuration key-value pair (repeatable)
    #[arg(
        short = 'c',
        value_name = "KEY=VALUE",
        action = clap::ArgAction::Append,
        value_parser = parse_config_override
    )]
    pub(crate) config_overrides: Vec<String>,

    #[command(subcommand)]
    pub(crate) command: Option<Commands>,
}

fn parse_config_override(input: &str) -> Result<String, String> {
    let (key, _) = input
        .split_once('=')
        .ok_or_else(|| "expected KEY=VALUE".to_string())?;
    if key.is_empty() {
        return Err("configuration key must not be empty".to_string());
    }

    Ok(input.to_string())
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    /// Write version information to configured file
    Version {
        /// Generate a changelog
        #[arg(long)]
        log: bool,

        /// Create a version tag
        #[arg(long)]
        tag: bool,
    },
    /// Write changelog to configured file
    Log,
    /// Print merged configuration of current working directory
    Config(ConfigOptions),
    /// Validate commit messages on conventional commit conformity
    Validate {
        #[arg(value_name = "FILEPATH_OR_MESSAGE", required = true)]
        file_or_message: String,
    },
    /// Print list of available examples
    Examples {
        #[command(subcommand)]
        command: Option<ExamplesCommands>,
    },
}

#[derive(Args, Default)]
pub(crate) struct ConfigOptions {
    #[command(flatten)]
    pub(crate) output_format: OutputFormatOptions,

    #[command(flatten)]
    source: ConfigSourceOptions,
}

#[derive(Args, Default)]
#[group(multiple = false)]
struct ConfigSourceOptions {
    #[arg(
        long,
        short,
        help = "Print the default configuration",
        // long_help = "Print the default configuration.\n\nSource:\n  built-in defaults"
    )]
    default: bool,

    #[arg(
        long,
        short,
        help = "Print configuration through the repository configuration file",
        long_help = "Print configuration merged from:\n  built-in defaults\n  repository-level settings"
    )]
    repo: bool,

    #[arg(
        long,
        short,
        help = "Print configuration through the local configuration file",
        long_help = "Print configuration merged from:\n  built-in defaults\n  repository-level settings\n  local subdirectory settings"
    )]
    local: bool,

    #[arg(
        long,
        short,
        help = "Print configuration through the environment variables",
        long_help = "Print configuration merged from:\n  built-in defaults\n  repository-level settings\n  local subdirectory settings\n  environment variables"
    )]
    env: bool,

    #[arg(
        long,
        short,
        help = "Print configuration through the specified configuration file",
        long_help = "Print configuration merged from:\n  built-in defaults\n  repository-level settings\n  local subdirectory settings\n  environment variables\n  the selected file"
    )]
    file: bool,

    #[arg(
        long,
        short,
        help = "Print configuration through the command-line overrides",
        long_help = "Print configuration merged from:\n  built-in defaults\n  repository-level settings\n  local subdirectory settings\n  environment variables\n  the selected file\n  command-line overrides"
    )]
    cli: bool,
}

#[derive(Args, Default)]
pub(crate) struct OutputFormatOptions {
    #[arg(
        long,
        help = "Format output as YAML",
        conflicts_with_all = ["toml", "json"]
    )]
    yaml: bool,

    #[arg(
        long,
        help = "Format output as TOML",
        conflicts_with_all = ["yaml", "json"]
    )]
    toml: bool,

    #[arg(
        long,
        help = "Format output as JSON",
        conflicts_with_all = ["yaml", "toml"]
    )]
    json: bool,
}

impl OutputFormatOptions {
    pub(crate) fn serialize<T: serde::Serialize>(&self, value: &T) -> anyhow::Result<String> {
        if self.yaml {
            Ok(serde_yaml::to_string(value)?)
        } else if self.json {
            Ok(serde_json::to_string_pretty(value)?)
        } else {
            Ok(toml::to_string_pretty(value)?)
        }
    }
}
