use serde::{Deserialize, Serialize};

/// Configuration values for generated version and changelog files.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {}
