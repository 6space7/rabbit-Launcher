pub mod modrinth;
pub mod curseforge;
pub mod resource_packs;
pub mod worlds;

use serde::{Deserialize, Serialize};

/// Unified mod search result from any platform
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModSearchResult {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub downloads: u64,
    pub icon_url: Option<String>,
    pub source: ModSource,
    pub categories: Vec<String>,
    pub updated: Option<String>,
    pub mc_versions: Vec<String>,
    pub loaders: Vec<String>,
}

/// A specific version/file of a mod
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModVersion {
    pub id: String,
    pub name: String,
    pub version_number: String,
    pub mc_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub download_url: String,
    pub filename: String,
    pub size: u64,
    pub dependencies: Vec<ModDependency>,
    pub source: ModSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModDependency {
    pub project_id: String,
    pub dependency_type: DependencyType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DependencyType {
    Required,
    Optional,
    Incompatible,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ModSource {
    Modrinth,
    CurseForge,
}

impl std::fmt::Display for ModSource {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ModSource::Modrinth => write!(f, "Modrinth"),
            ModSource::CurseForge => write!(f, "CurseForge"),
        }
    }
}
