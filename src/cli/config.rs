use crate::cli::ConfigOptions;
use crate::config::collection::Branches;
use anyhow::Result;

pub(crate) fn run(_options: &ConfigOptions) -> Result<()> {
    let config = Branches::new();
    let serialized = toml::to_string_pretty(&config)?;
    println!("{serialized}");
    Ok(())
}
