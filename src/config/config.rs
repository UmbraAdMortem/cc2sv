use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct Config {
    pub(crate) directory: PathBuf,
    changelog_file: PathBuf,
    changelog_template_file: PathBuf,
    version_file: PathBuf,
    version_file_key: String,
    version_template: String,
    version_strategy: VersionStrategy,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum VersionStrategy {
    Offset,
    Increment,
}

impl Config {
    pub(crate) fn new() -> Self {
        Config {
            directory: PathBuf::from("."),
            changelog_file: PathBuf::new(),
            changelog_template_file: PathBuf::new(),
            version_file: PathBuf::new(),
            version_file_key: String::new(),
            version_template: "v{}.{}.{}".into(),
            version_strategy: VersionStrategy::Offset,
        }
    }
}
