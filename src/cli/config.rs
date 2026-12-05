use crate::cli::ConfigOptions;
use anyhow::Result;

pub(crate) fn run(_options: &ConfigOptions) -> Result<()> {
    let config = crate::cli::examples::rust::default_repo_config();
    let serialized = serde_yaml::to_string(&config)?;
    println!("{serialized}");
    Ok(())
}
