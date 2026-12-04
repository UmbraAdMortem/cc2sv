use crate::config::{
    Config,
    collection::{Branches, Directories},
};
use std::path::PathBuf;

pub(crate) fn default_repo_config() -> Branches {
    let config = Config {
        changelog_file: PathBuf::from("CHANGELOG.md"),
        version_file: PathBuf::from("Cargo.toml"),
        version_file_key: "package.version".into(),
        ..Config::new()
    };

    Branches {
        default: Directories::from(vec![config]),
        ..Branches::new()
    }
}
