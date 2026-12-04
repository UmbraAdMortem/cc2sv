use crate::config::{
    Config, VersionStrategy,
    collection::{Branches, Directories},
};
use std::path::PathBuf;

pub(crate) fn default_repo_config() -> Branches {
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

    Branches {
        default: Directories::from(vec![default_config]),
        branches: vec![(
            "^(main|master)$".into(),
            Directories::from(vec![main_config]),
        )],
        ..Branches::new()
    }
}
