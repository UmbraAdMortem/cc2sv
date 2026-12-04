use crate::cli::ConfigOptions;
use anyhow::Result;

pub(crate) fn run(_options: &ConfigOptions) -> Result<()> {
    let config = crate::cli::examples::rust::default_repo_config();
    let serialized = toml::to_string_pretty(&config)?;
    println!("{serialized}");
    Ok(())
}
