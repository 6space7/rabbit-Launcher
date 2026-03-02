use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use tracing::info;

use super::{ModSearchResult, ModSource, ModVersion, ModDependency, DependencyType};

const CF_API: &str = "https://api.curseforge.com/v1";
const MC_GAME_ID: u32 = 432; // Minecraft game ID on CurseForge
const MODS_CLASS_ID: u32 = 6; // Mods category
const RESOURCE_PACKS_CLASS_ID: u32 = 12; // Resource Packs category

#[derive(Debug, Deserialize)]
pub struct CfSearchResponse {
    pub data: Vec<CfMod>,
    pub pagination: CfPagination,
}

#[derive(Debug, Deserialize)]
pub struct CfPagination {
    pub index: u64,
    #[serde(rename = "pageSize")]
    pub page_size: u64,
    #[serde(rename = "resultCount")]
    pub result_count: u64,
    #[serde(rename = "totalCount")]
    pub total_count: u64,
}

#[derive(Debug, Deserialize)]
pub struct CfMod {
    pub id: u64,
    pub name: String,
    pub summary: String,
    pub authors: Vec<CfAuthor>,
    #[serde(rename = "downloadCount")]
    pub download_count: u64,
    pub logo: Option<CfLogo>,
    pub categories: Vec<CfCategory>,
    #[serde(rename = "dateModified")]
    pub date_modified: Option<String>,
    #[serde(rename = "latestFilesIndexes")]
    pub latest_files_indexes: Vec<CfFileIndex>,
}

#[derive(Debug, Deserialize)]
pub struct CfAuthor {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct CfLogo {
    pub url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CfCategory {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct CfFileIndex {
    #[serde(rename = "gameVersion")]
    pub game_version: String,
    #[serde(rename = "modLoader")]
    pub mod_loader: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct CfFilesResponse {
    pub data: Vec<CfFile>,
}

#[derive(Debug, Deserialize)]
pub struct CfFile {
    pub id: u64,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "fileName")]
    pub file_name: String,
    #[serde(rename = "downloadUrl")]
    pub download_url: Option<String>,
    #[serde(rename = "fileLength")]
    pub file_length: u64,
    #[serde(rename = "gameVersions")]
    pub game_versions: Vec<String>,
    pub dependencies: Vec<CfDependency>,
    #[serde(rename = "sortableGameVersions")]
    pub sortable_game_versions: Option<Vec<CfSortableVersion>>,
}

#[derive(Debug, Deserialize)]
pub struct CfDependency {
    #[serde(rename = "modId")]
    pub mod_id: u64,
    #[serde(rename = "relationType")]
    pub relation_type: u32,
}

#[derive(Debug, Deserialize)]
pub struct CfSortableVersion {
    #[serde(rename = "gameVersion")]
    pub game_version: Option<String>,
    #[serde(rename = "gameVersionName")]
    pub game_version_name: String,
}

/// Search for mods on CurseForge
pub async fn search_mods(
    client: &Client,
    api_key: &str,
    query: &str,
    mc_version: Option<&str>,
    loader: Option<&str>,
    offset: u64,
    limit: u64,
) -> Result<(Vec<ModSearchResult>, u64)> {
    let mut url = format!(
        "{}/mods/search?gameId={}&classId={}&searchFilter={}&index={}&pageSize={}&sortField=2&sortOrder=desc",
        CF_API, MC_GAME_ID, MODS_CLASS_ID,
        urlencoding(query), offset, limit
    );

    if let Some(ver) = mc_version {
        url.push_str(&format!("&gameVersion={}", ver));
    }

    if let Some(ldr) = loader {
        let loader_type = match ldr {
            "fabric" => 4,
            "forge" => 1,
            "neoforge" => 6,
            "quilt" => 5,
            _ => 0,
        };
        if loader_type > 0 {
            url.push_str(&format!("&modLoaderType={}", loader_type));
        }
    }

    let response: CfSearchResponse = client
        .get(&url)
        .header("x-api-key", api_key)
        .header("Accept", "application/json")
        .send()
        .await?
        .json()
        .await?;

    let results = response
        .data
        .into_iter()
        .map(|m| {
            let mc_versions: Vec<String> = m
                .latest_files_indexes
                .iter()
                .map(|f| f.game_version.clone())
                .collect();

            ModSearchResult {
                id: m.id.to_string(),
                name: m.name,
                description: m.summary,
                author: m.authors.first().map(|a| a.name.clone()).unwrap_or_default(),
                downloads: m.download_count,
                icon_url: m.logo.and_then(|l| l.url),
                source: ModSource::CurseForge,
                categories: m.categories.into_iter().map(|c| c.name).collect(),
                updated: m.date_modified,
                mc_versions,
                loaders: vec![],
            }
        })
        .collect();

    Ok((results, response.pagination.total_count))
}

/// Search for resource packs on CurseForge
pub async fn search_resource_packs(
    client: &Client,
    api_key: &str,
    query: &str,
    mc_version: Option<&str>,
    offset: u64,
    limit: u64,
) -> Result<(Vec<ModSearchResult>, u64)> {
    let mut url = format!(
        "{}/mods/search?gameId={}&classId={}&searchFilter={}&index={}&pageSize={}&sortField=2&sortOrder=desc",
        CF_API, MC_GAME_ID, RESOURCE_PACKS_CLASS_ID,
        urlencoding(query), offset, limit
    );

    if let Some(ver) = mc_version {
        url.push_str(&format!("&gameVersion={}", ver));
    }

    let response: CfSearchResponse = client
        .get(&url)
        .header("x-api-key", api_key)
        .header("Accept", "application/json")
        .send()
        .await?
        .json()
        .await?;

    let results = response
        .data
        .into_iter()
        .map(|m| ModSearchResult {
            id: m.id.to_string(),
            name: m.name,
            description: m.summary,
            author: m.authors.first().map(|a| a.name.clone()).unwrap_or_default(),
            downloads: m.download_count,
            icon_url: m.logo.and_then(|l| l.url),
            source: ModSource::CurseForge,
            categories: m.categories.into_iter().map(|c| c.name).collect(),
            updated: m.date_modified,
            mc_versions: vec![],
            loaders: vec![],
        })
        .collect();

    Ok((results, response.pagination.total_count))
}

/// Get files (versions) for a CurseForge mod
pub async fn get_mod_files(
    client: &Client,
    api_key: &str,
    mod_id: &str,
    mc_version: Option<&str>,
    loader: Option<&str>,
) -> Result<Vec<ModVersion>> {
    let mut url = format!("{}/mods/{}/files?pageSize=50", CF_API, mod_id);

    if let Some(ver) = mc_version {
        url.push_str(&format!("&gameVersion={}", ver));
    }

    if let Some(ldr) = loader {
        let loader_type = match ldr {
            "fabric" => 4,
            "forge" => 1,
            "neoforge" => 6,
            "quilt" => 5,
            _ => 0,
        };
        if loader_type > 0 {
            url.push_str(&format!("&modLoaderType={}", loader_type));
        }
    }

    let response: CfFilesResponse = client
        .get(&url)
        .header("x-api-key", api_key)
        .header("Accept", "application/json")
        .send()
        .await?
        .json()
        .await?;

    let results = response
        .data
        .into_iter()
        .filter_map(|f| {
            let download_url = f.download_url?;
            Some(ModVersion {
                id: f.id.to_string(),
                name: f.display_name,
                version_number: f.file_name.clone(),
                mc_versions: f.game_versions.clone(),
                loaders: extract_loaders(&f.game_versions),
                download_url,
                filename: f.file_name,
                size: f.file_length,
                dependencies: f.dependencies.into_iter().map(|d| ModDependency {
                    project_id: d.mod_id.to_string(),
                    dependency_type: match d.relation_type {
                        3 => DependencyType::Required,
                        2 => DependencyType::Optional,
                        5 => DependencyType::Incompatible,
                        _ => DependencyType::Optional,
                    },
                }).collect(),
                source: ModSource::CurseForge,
            })
        })
        .collect();

    Ok(results)
}

/// Download a mod from CurseForge
pub async fn download_mod(
    client: &Client,
    api_key: &str,
    version: &ModVersion,
    dest_dir: &std::path::Path,
) -> Result<std::path::PathBuf> {
    let dest_path = dest_dir.join(&version.filename);
    std::fs::create_dir_all(dest_dir)?;

    info!("Downloading {} from CurseForge...", version.filename);
    let response = client
        .get(&version.download_url)
        .header("x-api-key", api_key)
        .send()
        .await?;

    let bytes = response.bytes().await?;
    std::fs::write(&dest_path, &bytes)?;

    Ok(dest_path)
}

/// Import a CurseForge modpack (manifest.json inside zip)
pub async fn import_modpack(
    client: &Client,
    api_key: &str,
    zip_path: &std::path::Path,
    instance_dir: &std::path::Path,
) -> Result<CfModpackInfo> {
    let file = std::fs::File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    // Read manifest.json
    let manifest_entry = archive.by_name("manifest.json")?;
    let manifest: CfManifest = serde_json::from_reader(manifest_entry)?;

    info!("Importing CurseForge modpack: {} v{}", manifest.name, manifest.version);

    let game_dir = instance_dir.join("minecraft");
    let mods_dir = game_dir.join("mods");
    std::fs::create_dir_all(&mods_dir)?;

    // Download each mod file
    for cf_file in &manifest.files {
        if let Ok(mod_file) = get_file_download_url(client, api_key, cf_file.project_id, cf_file.file_id).await {
            let dest = mods_dir.join(&mod_file.filename);
            info!("Downloading: {}", mod_file.filename);
            let response = client
                .get(&mod_file.download_url)
                .header("x-api-key", api_key)
                .send()
                .await?;
            let bytes = response.bytes().await?;
            std::fs::write(&dest, &bytes)?;
        }
    }

    // Extract overrides
    let overrides_dir = &manifest.overrides;
    let prefix = format!("{}/", overrides_dir);
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();

        if name.starts_with(&prefix) {
            let relative = name.trim_start_matches(&prefix);
            if relative.is_empty() || name.ends_with('/') {
                continue;
            }
            let dest = game_dir.join(relative);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut out = std::fs::File::create(&dest)?;
            std::io::copy(&mut entry, &mut out)?;
        }
    }

    let loader = manifest.minecraft.mod_loaders.first().map(|ml| {
        let parts: Vec<&str> = ml.id.split('-').collect();
        if parts.len() >= 2 {
            (parts[0].to_string(), parts[1..].join("-"))
        } else {
            (ml.id.clone(), String::new())
        }
    });

    Ok(CfModpackInfo {
        name: manifest.name,
        version: manifest.version,
        mc_version: manifest.minecraft.version,
        loader,
    })
}

async fn get_file_download_url(
    client: &Client,
    api_key: &str,
    project_id: u64,
    file_id: u64,
) -> Result<FileDownload> {
    let url = format!("{}/mods/{}/files/{}", CF_API, project_id, file_id);

    let response: serde_json::Value = client
        .get(&url)
        .header("x-api-key", api_key)
        .header("Accept", "application/json")
        .send()
        .await?
        .json()
        .await?;

    let data = response.get("data").ok_or_else(|| anyhow::anyhow!("No data in response"))?;
    let download_url = data.get("downloadUrl")
        .and_then(|u| u.as_str())
        .ok_or_else(|| anyhow::anyhow!("No download URL"))?
        .to_string();
    let filename = data.get("fileName")
        .and_then(|f| f.as_str())
        .unwrap_or("unknown.jar")
        .to_string();

    Ok(FileDownload { download_url, filename })
}

struct FileDownload {
    download_url: String,
    filename: String,
}

#[derive(Debug, Deserialize)]
struct CfManifest {
    name: String,
    version: String,
    minecraft: CfMinecraftInfo,
    files: Vec<CfManifestFile>,
    #[serde(default = "default_overrides")]
    overrides: String,
}

fn default_overrides() -> String {
    "overrides".to_string()
}

#[derive(Debug, Deserialize)]
struct CfMinecraftInfo {
    version: String,
    #[serde(rename = "modLoaders")]
    mod_loaders: Vec<CfModLoader>,
}

#[derive(Debug, Deserialize)]
struct CfModLoader {
    id: String,
    primary: bool,
}

#[derive(Debug, Deserialize)]
struct CfManifestFile {
    #[serde(rename = "projectID")]
    project_id: u64,
    #[serde(rename = "fileID")]
    file_id: u64,
    required: bool,
}

#[derive(Debug, Clone)]
pub struct CfModpackInfo {
    pub name: String,
    pub version: String,
    pub mc_version: String,
    pub loader: Option<(String, String)>,
}

fn extract_loaders(game_versions: &[String]) -> Vec<String> {
    let known_loaders = ["Fabric", "Forge", "NeoForge", "Quilt"];
    game_versions
        .iter()
        .filter(|v| known_loaders.contains(&v.as_str()))
        .map(|v| v.to_lowercase())
        .collect()
}

fn urlencoding(s: &str) -> String {
    s.replace(' ', "+")
        .replace('&', "%26")
        .replace('=', "%3D")
}
