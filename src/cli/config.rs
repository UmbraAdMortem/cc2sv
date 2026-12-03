use crate::cli::ConfigOptions;
use crate::config::collection::Branchs;
use anyhow::Result;

pub(crate) fn run(_options: &ConfigOptions) -> Result<()> {
    let config = Branchs::new();
    let serialized = toml::to_string_pretty(&config)?;
    println!("{serialized}");
    Ok(())
}
