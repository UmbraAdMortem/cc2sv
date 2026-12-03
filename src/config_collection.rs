use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    collections::BTreeMap,
    path::{Component, PathBuf},
};

use crate::config_collection::VersionStrategy::Increment;

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct ConfigCollection {
    default: BranchConfig,
    branches: Vec<(String, BranchConfig)>,
}

type BranchConfig = BTreeMap<(Reverse<usize>, PathBuf), Config>;

#[derive(Debug, Deserialize, Serialize)]
struct Config {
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

impl ConfigCollection {
    pub(crate) fn new() -> Self {
        let mut directories = BranchConfig::new();

        let path = PathBuf::from(".");
        directories.insert((Reverse(Self::depth(&path)), path), Config::new());

        ConfigCollection {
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

impl Config {
    fn new() -> Self {
        Config {
            changelog_file: None,
            changelog_template_file: None,
            version_file: None,
            version_file_key: None,
            version_template: "v{}.{}.{}".into(),
            version_strategy: Increment,
        }
    }
}
