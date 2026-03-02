use anyhow::Result;
use std::path::Path;

use super::rules::evaluate_rules;
use super::version::VersionInfo;
use crate::core::download::DownloadItem;
use crate::utils::paths;

/// Resolve which libraries need to be downloaded for this version
pub fn resolve_libraries(version: &VersionInfo) -> Vec<DownloadItem> {
    let mut items = Vec::new();
    let lib_dir = paths::libraries_dir();

    for lib in &version.libraries {
        // Check OS rules
        if let Some(ref rules) = lib.rules {
            if !evaluate_rules(rules) {
                continue;
            }
        }

        // Main artifact
        if let Some(ref downloads) = lib.downloads {
            if let Some(ref artifact) = downloads.artifact {
                let path = lib_dir.join(&artifact.path);
                items.push(DownloadItem {
                    url: artifact.url.clone(),
                    path,
                    sha1: Some(artifact.sha1.clone()),
                    size: Some(artifact.size),
                    display_name: lib.name.clone(),
                });
            }

            // Native classifiers
            if let Some(ref natives_map) = lib.natives {
                let os = paths::os_name();
                if let Some(classifier_key) = natives_map.get(os) {
                    // Replace ${arch} placeholder
                    let arch_bits = if paths::os_arch() == "x86_64" {
                        "64"
                    } else {
                        "32"
                    };
                    let classifier = classifier_key.replace("${arch}", arch_bits);

                    if let Some(ref classifiers) = downloads.classifiers {
                        if let Some(native_artifact) = classifiers.get(&classifier) {
                            let path = lib_dir.join(&native_artifact.path);
                            items.push(DownloadItem {
                                url: native_artifact.url.clone(),
                                path,
                                sha1: Some(native_artifact.sha1.clone()),
                                size: Some(native_artifact.size),
                                display_name: format!("{} (native)", lib.name),
                            });
                        }
                    }
                }
            }
        } else if let Some(ref url_base) = lib.url {
            // Maven-style URL resolution (used by mod loaders)
            if let Some((path, url)) = maven_to_path_url(&lib.name, url_base) {
                let full_path = lib_dir.join(&path);
                items.push(DownloadItem {
                    url,
                    path: full_path,
                    sha1: None,
                    size: None,
                    display_name: lib.name.clone(),
                });
            }
        } else {
            // Default Maven central / Mojang libraries URL
            if let Some((path, url)) =
                maven_to_path_url(&lib.name, "https://libraries.minecraft.net/")
            {
                let full_path = lib_dir.join(&path);
                items.push(DownloadItem {
                    url,
                    path: full_path,
                    sha1: None,
                    size: None,
                    display_name: lib.name.clone(),
                });
            }
        }
    }

    items
}

/// Convert Maven coordinate (group:artifact:version) to a path and URL
pub fn maven_to_path_url(name: &str, base_url: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return None;
    }

    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];

    // Handle classifier (group:artifact:version:classifier)
    let (_filename, path) = if parts.len() >= 4 {
        let classifier = parts[3];
        let filename = format!("{}-{}-{}.jar", artifact, version, classifier);
        let path = format!("{}/{}/{}/{}", group, artifact, version, filename);
        (filename, path)
    } else {
        let filename = format!("{}-{}.jar", artifact, version);
        let path = format!("{}/{}/{}/{}", group, artifact, version, filename);
        (filename, path)
    };

    let base = base_url.trim_end_matches('/');
    let url = format!("{}/{}", base, path);

    Some((path, url))
}

/// Get the classpath for launching
pub fn build_classpath(version: &VersionInfo, client_jar: &Path) -> String {
    let lib_dir = paths::libraries_dir();
    let separator = if cfg!(windows) { ";" } else { ":" };

    let mut paths: Vec<String> = Vec::new();

    for lib in &version.libraries {
        // Check OS rules
        if let Some(ref rules) = lib.rules {
            if !evaluate_rules(rules) {
                continue;
            }
        }

        // Skip natives-only libraries from classpath
        if lib
            .downloads
            .as_ref()
            .and_then(|d| d.artifact.as_ref())
            .is_none()
            && lib.natives.is_some()
        {
            continue;
        }

        if let Some(ref downloads) = lib.downloads {
            if let Some(ref artifact) = downloads.artifact {
                let path = lib_dir.join(&artifact.path);
                if path.exists() {
                    paths.push(path.to_string_lossy().to_string());
                }
            }
        } else {
            // Maven-style
            let base = lib
                .url
                .as_deref()
                .unwrap_or("https://libraries.minecraft.net/");
            if let Some((rel_path, _)) = maven_to_path_url(&lib.name, base) {
                let path = lib_dir.join(&rel_path);
                if path.exists() {
                    paths.push(path.to_string_lossy().to_string());
                }
            }
        }
    }

    // Add client jar last
    paths.push(client_jar.to_string_lossy().to_string());

    paths.join(separator)
}

/// Extract native libraries to a temporary directory
pub fn extract_natives(version: &VersionInfo, natives_dir: &Path) -> Result<()> {
    let lib_dir = paths::libraries_dir();
    std::fs::create_dir_all(natives_dir)?;

    for lib in &version.libraries {
        if let Some(ref rules) = lib.rules {
            if !evaluate_rules(rules) {
                continue;
            }
        }

        if let Some(ref natives_map) = lib.natives {
            let os = paths::os_name();
            if let Some(classifier_key) = natives_map.get(os) {
                let arch_bits = if paths::os_arch() == "x86_64" {
                    "64"
                } else {
                    "32"
                };
                let classifier = classifier_key.replace("${arch}", arch_bits);

                if let Some(ref downloads) = lib.downloads {
                    if let Some(ref classifiers) = downloads.classifiers {
                        if let Some(native_artifact) = classifiers.get(&classifier) {
                            let jar_path = lib_dir.join(&native_artifact.path);
                            if jar_path.exists() {
                                extract_jar_natives(&jar_path, natives_dir, lib.extract.as_ref())?;
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

fn extract_jar_natives(
    jar_path: &Path,
    dest: &Path,
    extract_rules: Option<&super::version::ExtractRules>,
) -> Result<()> {
    let file = std::fs::File::open(jar_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    let exclude_prefixes: Vec<&str> = extract_rules
        .map(|r| r.exclude.iter().map(|s| s.as_str()).collect())
        .unwrap_or_default();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();

        // Skip directories and excluded paths
        if name.ends_with('/') {
            continue;
        }
        if exclude_prefixes
            .iter()
            .any(|prefix| name.starts_with(prefix))
        {
            continue;
        }

        let out_path = dest.join(&name);
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut out_file = std::fs::File::create(&out_path)?;
        std::io::copy(&mut entry, &mut out_file)?;
    }

    Ok(())
}
