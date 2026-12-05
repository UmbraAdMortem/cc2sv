use crate::config::{
    Config, VersionStrategy,
    collection::{Collection, Directories},
};
use indexmap::IndexMap;
use std::path::PathBuf;

pub(crate) fn default_repo_config() -> Collection {
    let default_config = Config {
        changelog_file: PathBuf::from("CHANGELOG.md"),
        version_file: PathBuf::from("Cargo.toml"),
        version_file_key: "package.version".into(),
        ..Config::new()
    };
    let main_config = Config {
        version_strategy: VersionStrategy::Increment,
        ..default_config.clone()
    };

    Collection {
        default: Directories::from(vec![default_config]),
        branches: IndexMap::from([(
            "^(main|master)$".into(),
            Directories::from(vec![main_config]),
        )]),
        ..Collection::new()
    }
}
