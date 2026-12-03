use clap::{CommandFactory, Subcommand};

use crate::cli::Cli;

#[derive(Subcommand)]
pub(crate) enum ExamplesCommands {
    /// Print config for simple Rust repository
    Rust,
}

pub(crate) fn run(command: Option<&ExamplesCommands>) -> anyhow::Result<()> {
    if command.is_none() {
        let commands = Cli::command()
            .find_subcommand_mut("examples")
            .expect("examples subcommand is defined")
            .render_help()
            .to_string();

        let command_list = commands
            .split_once("Commands:")
            .and_then(|(_, commands)| commands.split_once("help"))
            .map(|(commands, _)| commands)
            .ok_or_else(|| anyhow::anyhow!("Could not extract examples commands from help"))?;

        print!("\x1b[1;4mList of configuration examples:\x1b[0m{command_list}\n");
        return Ok(());
    }

    return Err(anyhow::anyhow!("Feature has not been implemented yet"));
}
