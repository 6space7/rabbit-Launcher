pub mod fabric;
pub mod forge;
pub mod neoforge;
pub mod quilt;

use serde::{Deserialize, Serialize};

/// A mod loader version that can be installed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoaderVersion {
    pub version: String,
    pub stable: bool,
}
