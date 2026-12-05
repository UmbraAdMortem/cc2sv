use super::Config;
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{
    cmp::Reverse,
    collections::BTreeMap,
    path::{Component, PathBuf},
};

#[derive(Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub(crate) struct Collection {
    pub(crate) default: Directories,
    pub(crate) branches: IndexMap<String, Directories>,
}

impl Collection {
    pub(crate) fn new() -> Self {
        let mut directories = Directories::default();
        directories.insert(Config::new());

        Collection {
            default: directories,
            branches: IndexMap::new(),
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Directories(BTreeMap<(Reverse<usize>, PathBuf), Config>);

impl Directories {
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

impl From<Vec<Config>> for Directories {
    fn from(configs: Vec<Config>) -> Self {
        let mut directories = Self::default();
        for config in configs {
            directories.insert(config);
        }
        directories
    }
}

impl Serialize for Directories {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.values().collect::<Vec<_>>().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Directories {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let configs = Vec::<Config>::deserialize(deserializer)?;
        Ok(Self::from(configs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_deserialize_equality_yaml() {
        let mut collection = Collection::new();
        let mut branch = Directories::default();
        branch.insert(Config::new());
        collection
            .branches
            .insert("^release/.*".to_string(), branch);

        let serialized = serde_yaml::to_string(&collection).unwrap();
        let deserialized: Collection = serde_yaml::from_str(&serialized).unwrap();
        assert_eq!(deserialized, collection);
    }

    #[test]
    fn test_serialize_deserialize_equality_toml() {
        let mut collection = Collection::new();
        let mut branch = Directories::default();
        branch.insert(Config::new());
        collection
            .branches
            .insert("^release/.*".to_string(), branch);

        let serialized = toml::to_string_pretty(&collection).unwrap();
        let deserialized: Collection = toml::from_str(&serialized).unwrap();
        assert_eq!(deserialized, collection);
    }

    #[test]
    fn test_serialize_deserialize_equality_json() {
        let mut collection = Collection::new();
        let mut branch = Directories::default();
        branch.insert(Config::new());
        collection
            .branches
            .insert("^release/.*".to_string(), branch);

        let serialized = serde_json::to_string_pretty(&collection).unwrap();
        let deserialized: Collection = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, collection);
    }
}
