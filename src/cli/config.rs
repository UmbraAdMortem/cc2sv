use crate::cli::ConfigOptions;
use anyhow::Result;

pub(crate) fn run(options: &ConfigOptions) -> Result<()> {
    let config = crate::cli::examples::rust::default_repo_config();
    let serialized = options.output_format.serialize(&config)?;
    println!("{serialized}");
    Ok(())
}
