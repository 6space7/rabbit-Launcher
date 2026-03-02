use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use tracing::info;

use super::{ModSearchResult, ModSource, ModVersion, ModDependency, DependencyType};

const MODRINTH_API: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Deserialize)]
pub struct SearchResponse {
    pub hits: Vec<SearchHit>,
    pub total_hits: u64,
    pub offset: u64,
    pub limit: u64,
}

#[derive(Debug, Deserialize)]
pub struct SearchHit {
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub downloads: u64,
    pub icon_url: Option<String>,
    pub categories: Vec<String>,
    pub date_modified: Option<String>,
    pub versions: Vec<String>,
    #[serde(default)]
    pub display_categories: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ProjectVersion {
    pub id: String,
    pub name: String,
    pub version_number: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub files: Vec<VersionFile>,
    pub dependencies: Vec<Dependency>,
}

#[derive(Debug, Deserialize)]
pub struct VersionFile {
    pub url: String,
    pub filename: String,
    pub size: u64,
    pub primary: bool,
}

#[derive(Debug, Deserialize)]
pub struct Dependency {
    pub project_id: Option<String>,
    pub dependency_type: String,
}

/// Search for mods on Modrinth
pub async fn search_mods(
    client: &Client,
    query: &str,
    mc_version: Option<&str>,
    loader: Option<&str>,
    offset: u64,
    limit: u64,
) -> Result<(Vec<ModSearchResult>, u64)> {
    let mut url = format!(
        "{}/search?query={}&limit={}&offset={}&index=relevance",
        MODRINTH_API,
        urlencoding(query),
        limit,
        offset
    );

    // Build facets
    let mut facets = Vec::new();
    facets.push(r#"["project_type:mod"]"#.to_string());

    if let Some(ver) = mc_version {
        facets.push(format!(r#"["versions:{}"]"#, ver));
    }
    if let Some(ldr) = loader {
        facets.push(format!(r#"["categories:{}"]"#, ldr));
    }

    if !facets.is_empty() {
        url.push_str(&format!("&facets=[{}]", facets.join(",")));
    }

    let response: SearchResponse = client
        .get(&url)
        .header("User-Agent", "minecraft-rabbit/1.0.0")
        .send()
        .await?
        .json()
        .await?;

    let results = response
        .hits
        .into_iter()
        .map(|h| ModSearchResult {
            id: h.project_id,
            name: h.title,
            description: h.description,
            author: h.author,
            downloads: h.downloads,
            icon_url: h.icon_url,
            source: ModSource::Modrinth,
            categories: h.categories,
            updated: h.date_modified,
            mc_versions: h.versions,
            loaders: h.display_categories,
        })
        .collect();

    Ok((results, response.total_hits))
}

/// Search for resource packs on Modrinth
pub async fn search_resource_packs(
    client: &Client,
    query: &str,
    mc_version: Option<&str>,
    offset: u64,
    limit: u64,
) -> Result<(Vec<ModSearchResult>, u64)> {
    let mut url = format!(
        "{}/search?query={}&limit={}&offset={}&index=relevance",
        MODRINTH_API,
        urlencoding(query),
        limit,
        offset
    );

    let mut facets = Vec::new();
    facets.push(r#"["project_type:resourcepack"]"#.to_string());

    if let Some(ver) = mc_version {
        facets.push(format!(r#"["versions:{}"]"#, ver));
    }

    url.push_str(&format!("&facets=[{}]", facets.join(",")));

    let response: SearchResponse = client
        .get(&url)
        .header("User-Agent", "minecraft-rabbit/1.0.0")
        .send()
        .await?
        .json()
        .await?;

    let results = response
        .hits
        .into_iter()
        .map(|h| ModSearchResult {
            id: h.project_id,
            name: h.title,
            description: h.description,
            author: h.author,
            downloads: h.downloads,
            icon_url: h.icon_url,
            source: ModSource::Modrinth,
            categories: h.categories,
            updated: h.date_modified,
            mc_versions: h.versions,
            loaders: vec![],
        })
        .collect();

    Ok((results, response.total_hits))
}

/// Get versions of a project
pub async fn get_project_versions(
    client: &Client,
    project_id: &str,
    mc_version: Option<&str>,
    loader: Option<&str>,
) -> Result<Vec<ModVersion>> {
    let mut url = format!("{}/project/{}/version", MODRINTH_API, project_id);

    let mut params = Vec::new();
    if let Some(ver) = mc_version {
        params.push(format!(r#"game_versions=["{}"]"#, ver));
    }
    if let Some(ldr) = loader {
        params.push(format!(r#"loaders=["{}"]"#, ldr));
    }

    if !params.is_empty() {
        url.push('?');
        url.push_str(&params.join("&"));
    }

    let versions: Vec<ProjectVersion> = client
        .get(&url)
        .header("User-Agent", "minecraft-rabbit/1.0.0")
        .send()
        .await?
        .json()
        .await?;

    let results = versions
        .into_iter()
        .filter_map(|v| {
            let primary_file = v.files.iter().find(|f| f.primary).or(v.files.first())?;
            Some(ModVersion {
                id: v.id,
                name: v.name,
                version_number: v.version_number,
                mc_versions: v.game_versions,
                loaders: v.loaders,
                download_url: primary_file.url.clone(),
                filename: primary_file.filename.clone(),
                size: primary_file.size,
                dependencies: v.dependencies.into_iter().filter_map(|d| {
                    Some(ModDependency {
                        project_id: d.project_id?,
                        dependency_type: match d.dependency_type.as_str() {
                            "required" => DependencyType::Required,
                            "optional" => DependencyType::Optional,
                            "incompatible" => DependencyType::Incompatible,
                            _ => DependencyType::Optional,
                        },
                    })
                }).collect(),
                source: ModSource::Modrinth,
            })
        })
        .collect();

    Ok(results)
}

/// Download a mod file
pub async fn download_mod(
    client: &Client,
    version: &ModVersion,
    dest_dir: &std::path::Path,
) -> Result<std::path::PathBuf> {
    let dest_path = dest_dir.join(&version.filename);
    std::fs::create_dir_all(dest_dir)?;

    info!("Downloading {} from Modrinth...", version.filename);
    let response = client
        .get(&version.download_url)
        .header("User-Agent", "minecraft-rabbit/1.0.0")
        .send()
        .await?;

    let bytes = response.bytes().await?;
    std::fs::write(&dest_path, &bytes)?;

    Ok(dest_path)
}

/// Import a Modrinth modpack (.mrpack)
pub async fn import_modpack(
    client: &Client,
    mrpack_path: &std::path::Path,
    instance_dir: &std::path::Path,
) -> Result<ModpackInfo> {
    let file = std::fs::File::open(mrpack_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    // Read modrinth.index.json
    let index_entry = archive.by_name("modrinth.index.json")?;
    let index: ModpackIndex = serde_json::from_reader(index_entry)?;

    info!("Importing modpack: {} v{}", index.name, index.version_id);

    // Download all files listed in the index
    let game_dir = instance_dir.join("minecraft");
    std::fs::create_dir_all(&game_dir)?;

    for file_entry in &index.files {
        if let Some(url) = file_entry.downloads.first() {
            let dest = game_dir.join(&file_entry.path);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }

            info!("Downloading: {}", file_entry.path);
            let response = client
                .get(url)
                .header("User-Agent", "minecraft-rabbit/1.0.0")
                .send()
                .await?;
            let bytes = response.bytes().await?;
            std::fs::write(&dest, &bytes)?;
        }
    }

    // Extract overrides
    let override_prefixes = ["overrides/", "client-overrides/"];
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();

        for prefix in &override_prefixes {
            if name.starts_with(prefix) {
                let relative = name.trim_start_matches(prefix);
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
    }

    let mc_version = index.dependencies.get("minecraft").cloned().unwrap_or_default();
    let loader = if let Some(v) = index.dependencies.get("fabric-loader") {
        Some(("fabric".to_string(), v.clone()))
    } else if let Some(v) = index.dependencies.get("quilt-loader") {
        Some(("quilt".to_string(), v.clone()))
    } else if let Some(v) = index.dependencies.get("forge") {
        Some(("forge".to_string(), v.clone()))
    } else if let Some(v) = index.dependencies.get("neoforge") {
        Some(("neoforge".to_string(), v.clone()))
    } else {
        None
    };

    Ok(ModpackInfo {
        name: index.name,
        version: index.version_id,
        mc_version,
        loader,
    })
}

#[derive(Debug, Deserialize)]
struct ModpackIndex {
    name: String,
    version_id: String,
    dependencies: std::collections::HashMap<String, String>,
    files: Vec<ModpackFile>,
}

#[derive(Debug, Deserialize)]
struct ModpackFile {
    path: String,
    downloads: Vec<String>,
    #[serde(default)]
    file_size: u64,
}

#[derive(Debug, Clone)]
pub struct ModpackInfo {
    pub name: String,
    pub version: String,
    pub mc_version: String,
    pub loader: Option<(String, String)>, // (loader_name, loader_version)
}

fn urlencoding(s: &str) -> String {
    s.replace(' ', "+")
        .replace('&', "%26")
        .replace('=', "%3D")
        .replace('#', "%23")
}
