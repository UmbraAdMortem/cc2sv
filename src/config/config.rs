use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct Config {
    pub(crate) directory: PathBuf,
    pub(crate) changelog_file: PathBuf,
    pub(crate) changelog_template_file: PathBuf,
    pub(crate) version_file: PathBuf,
    pub(crate) version_file_key: String,
    pub(crate) version_template: String,
    pub(crate) version_strategy: VersionStrategy,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum VersionStrategy {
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
