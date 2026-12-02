use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    collections::BTreeMap,
    path::{Component, PathBuf},
};

use crate::config::VersionStrategy::Increment;

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct Config {
    default: BranchConfig,
    branches: Vec<(String, BranchConfig)>,
}

type BranchConfig = BTreeMap<(Reverse<usize>, PathBuf), DirectoryConfig>;

#[derive(Debug, Deserialize, Serialize)]
struct DirectoryConfig {
    changelog_file: Option<PathBuf>,
    changelog_template_file: Option<PathBuf>,
    version_file: Option<PathBuf>,
    version_file_key: Option<String>,
    version_template: String,
    version_strategy: VersionStrategy,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum VersionStrategy {
    Increment,
    Offset,
}

impl Config {
    pub(crate) fn new() -> Self {
        let mut directories = BranchConfig::new();

        let path = PathBuf::from(".");
        directories.insert((Reverse(Self::depth(&path)), path), DirectoryConfig::new());

        Config {
            default: directories,
            branches: Vec::new(),
        }
    }

    fn depth(path: &PathBuf) -> usize {
        path.components()
            .filter(|component| matches!(component, Component::Normal(_)))
            .count()
    }
}

impl DirectoryConfig {
    fn new() -> Self {
        DirectoryConfig {
            changelog_file: None,
            changelog_template_file: None,
            version_file: None,
            version_file_key: None,
            version_template: "v{}.{}.{}".into(),
            version_strategy: Increment,
        }
    }
}
