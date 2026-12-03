use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{
    cmp::Reverse,
    collections::BTreeMap,
    path::{Component, PathBuf},
};

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct ConfigCollection {
    branches: Vec<(String, BranchConfig)>,
    default: BranchConfig,
}

#[derive(Debug, Default)]
struct BranchConfig(BTreeMap<(Reverse<usize>, PathBuf), Config>);

impl BranchConfig {
    fn insert(&mut self, config: Config) {
        let path = config.directory.clone();
        self.0.insert((Reverse(Self::depth(&path)), path), config);
    }

    fn depth(path: &PathBuf) -> usize {
        path.components()
            .filter(|component| matches!(component, Component::Normal(_)))
            .count()
    }
}

impl Serialize for BranchConfig {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.values().collect::<Vec<_>>().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for BranchConfig {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let configs = Vec::<Config>::deserialize(deserializer)?;
        let mut branch = Self::default();
        for config in configs {
            branch.insert(config);
        }
        Ok(branch)
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Config {
    directory: PathBuf,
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

impl ConfigCollection {
    pub(crate) fn new() -> Self {
        let mut directories = BranchConfig::default();
        directories.insert(Config::new());

        ConfigCollection {
            default: directories,
            branches: Vec::new(),
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branch_configs_round_trip_as_value_sequences() {
        let mut collection = ConfigCollection::new();
        let mut branch = BranchConfig::default();
        branch.insert(Config::new());
        collection
            .branches
            .push(("^release/.*".to_string(), branch));

        let serialized = toml::to_string_pretty(&collection).unwrap();
        let deserialized: ConfigCollection = toml::from_str(&serialized).unwrap();

        assert_eq!(deserialized.default.0.len(), 1);
        let ((Reverse(depth), path), config) = deserialized.default.0.iter().next().unwrap();
        assert_eq!(path, &config.directory);
        assert_eq!(*depth, BranchConfig::depth(path));
        assert_eq!(deserialized.branches.len(), 1);
        assert_eq!(deserialized.branches[0].0, "^release/.*");
        assert_eq!(deserialized.branches[0].1.0.len(), 1);
    }
}
