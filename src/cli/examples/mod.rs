use clap::{CommandFactory, Subcommand};

use crate::cli::{Cli, OutputFormatOptions};

pub(crate) mod rust;

#[derive(Subcommand)]
pub(crate) enum ExamplesCommands {
    /// Print config for simple Rust repository
    Rust(OutputFormatOptions),
}

pub(crate) fn run(command: Option<&ExamplesCommands>) -> anyhow::Result<()> {
    let Some(command) = command else {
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
    };

    #[allow(unreachable_patterns)]
    match command {
        ExamplesCommands::Rust(output_format) => {
            let config = rust::default_repo_config();
            let serialized = output_format.serialize(&config)?;
            println!("{serialized}");
            Ok(())
        }
        _ => Err(anyhow::anyhow!("Feature has not been implemented yet")),
    }
}
