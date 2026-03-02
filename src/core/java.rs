use anyhow::Result;
use std::path::PathBuf;
use tracing::info;

#[derive(Debug, Clone)]
pub struct JavaInstallation {
    pub path: PathBuf,
    pub version: String,
    pub major_version: u32,
    pub is_64bit: bool,
    pub vendor: String,
}

/// Download and install a Java runtime from Adoptium (Eclipse Temurin).
/// Returns the path to the `bin/java` binary on success.
pub async fn download_java(
    client: &reqwest::Client,
    major_version: u32,
    progress_tx: std::sync::mpsc::Sender<JavaInstallProgress>,
) -> Result<JavaInstallation> {
    use std::io::Write;

    let _ = progress_tx.send(JavaInstallProgress::Status(format!(
        "Querying Adoptium API for Java {}...",
        major_version
    )));

    // Map our OS/arch names to Adoptium's naming convention
    let os = match crate::utils::paths::os_name() {
        "osx" => "mac",
        other => other,
    };
    let arch = match crate::utils::paths::os_arch() {
        "x86_64" => "x64",
        other => other,
    };

    let api_url = format!(
        "https://api.adoptium.net/v3/assets/latest/{}/hotspot?os={}&architecture={}&image_type=jdk",
        major_version, os, arch
    );

    let _ = progress_tx.send(JavaInstallProgress::Status(format!(
        "Fetching Java {} release info...",
        major_version
    )));

    let resp = client.get(&api_url).send().await?;
    if !resp.status().is_success() {
        anyhow::bail!(
            "Adoptium API returned status {} for Java {}",
            resp.status(),
            major_version
        );
    }

    let assets: Vec<serde_json::Value> = resp.json().await?;
    let asset = assets
        .first()
        .ok_or_else(|| anyhow::anyhow!("No Adoptium release found for Java {} on {}/{}", major_version, os, arch))?;

    // Extract download URL and file name
    let binary = asset
        .get("binary")
        .ok_or_else(|| anyhow::anyhow!("Missing 'binary' in API response"))?;
    let package = binary
        .get("package")
        .ok_or_else(|| anyhow::anyhow!("Missing 'package' in API response"))?;
    let download_url = package
        .get("link")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("Missing download link"))?;
    let file_name = package
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("Missing file name"))?;
    let file_size = package
        .get("size")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);

    let _ = progress_tx.send(JavaInstallProgress::Status(format!(
        "Downloading {} ({:.1} MB)...",
        file_name,
        file_size as f64 / 1_048_576.0
    )));

    // Download the archive
    let mut response = client.get(download_url).send().await?;
    if !response.status().is_success() {
        anyhow::bail!("Failed to download Java: HTTP {}", response.status());
    }

    let total_size = response.content_length().unwrap_or(file_size);
    let temp_dir = std::env::temp_dir().join("minecraft-rabbit-java");
    std::fs::create_dir_all(&temp_dir)?;
    let archive_path = temp_dir.join(file_name);

    let mut file = std::fs::File::create(&archive_path)?;
    let mut downloaded: u64 = 0;

    while let Some(chunk) = response.chunk().await? {
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;
        if total_size > 0 {
            let pct = (downloaded as f64 / total_size as f64 * 100.0) as u32;
            let _ = progress_tx.send(JavaInstallProgress::Progress(
                pct.min(100),
                format!(
                    "Downloading Java {}... {:.1}/{:.1} MB",
                    major_version,
                    downloaded as f64 / 1_048_576.0,
                    total_size as f64 / 1_048_576.0
                ),
            ));
        }
    }
    drop(file);

    let _ = progress_tx.send(JavaInstallProgress::Status(format!(
        "Extracting Java {}...",
        major_version
    )));

    // Prepare install directory
    let install_dir = crate::utils::paths::java_dir().join(format!("java-{}-temurin", major_version));
    if install_dir.exists() {
        std::fs::remove_dir_all(&install_dir)?;
    }
    std::fs::create_dir_all(&install_dir)?;

    // Extract archive
    if file_name.ends_with(".tar.gz") || file_name.ends_with(".tgz") {
        extract_tar_gz(&archive_path, &install_dir)?;
    } else if file_name.ends_with(".zip") {
        extract_zip(&archive_path, &install_dir)?;
    } else {
        anyhow::bail!("Unsupported archive format: {}", file_name);
    }

    // Clean up temp file
    let _ = std::fs::remove_file(&archive_path);

    // Find the java binary inside the extracted directory.
    // Adoptium archives typically contain a top-level directory like "jdk-17.0.9+9".
    // We need to find bin/java inside that.
    let java_binary = find_java_in_dir(&install_dir)?;

    // Make it executable on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&java_binary, std::fs::Permissions::from_mode(0o755));
    }

    let _ = progress_tx.send(JavaInstallProgress::Status(format!(
        "Java {} installed successfully!",
        major_version
    )));

    // Probe the installed Java to get full info
    if let Some(installation) = probe_java(&java_binary) {
        info!(
            "Installed Java {}: {:?}",
            installation.version, installation.path
        );
        Ok(installation)
    } else {
        // Fallback: return a basic installation struct
        Ok(JavaInstallation {
            path: java_binary,
            version: format!("{}", major_version),
            major_version,
            is_64bit: true,
            vendor: "Eclipse Adoptium".to_string(),
        })
    }
}

/// Progress updates from the Java download process
#[derive(Debug, Clone)]
pub enum JavaInstallProgress {
    /// General status message
    Status(String),
    /// Percentage (0-100) and description
    Progress(u32, String),
}

fn extract_tar_gz(archive_path: &PathBuf, dest_dir: &PathBuf) -> Result<()> {
    let file = std::fs::File::open(archive_path)?;
    let gz = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(gz);
    archive.unpack(dest_dir)?;
    Ok(())
}

fn extract_zip(archive_path: &PathBuf, dest_dir: &PathBuf) -> Result<()> {
    let file = std::fs::File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    archive.extract(dest_dir)?;
    Ok(())
}

fn find_java_in_dir(dir: &PathBuf) -> Result<PathBuf> {
    let java_name = if cfg!(windows) { "java.exe" } else { "java" };

    // Check direct bin/java
    let direct = dir.join("bin").join(java_name);
    if direct.exists() {
        return Ok(direct);
    }

    // Check Contents/Home/bin/java (macOS JDK bundles)
    let mac_direct = dir.join("Contents").join("Home").join("bin").join(java_name);
    if mac_direct.exists() {
        return Ok(mac_direct);
    }

    // Check one level down (the extracted top-level dir)
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let sub_bin = path.join("bin").join(java_name);
                if sub_bin.exists() {
                    return Ok(sub_bin);
                }
                // macOS structure
                let sub_mac = path.join("Contents").join("Home").join("bin").join(java_name);
                if sub_mac.exists() {
                    return Ok(sub_mac);
                }
            }
        }
    }

    anyhow::bail!("Could not find java binary in extracted archive at {:?}", dir)
}

/// Auto-detect Java installations on the system
pub fn detect_java_installations() -> Vec<JavaInstallation> {
    let mut installations = Vec::new();
    let mut checked_paths: Vec<PathBuf> = Vec::new();

    // Common Java locations by OS
    let search_dirs = get_search_directories();

    for dir in &search_dirs {
        if !dir.exists() {
            continue;
        }

        // Look for java binary
        let java_paths = find_java_binaries(dir);
        for java_path in java_paths {
            let canonical = java_path.canonicalize().unwrap_or(java_path.clone());
            if checked_paths.contains(&canonical) {
                continue;
            }
            checked_paths.push(canonical);

            if let Some(installation) = probe_java(&java_path) {
                info!(
                    "Found Java {}: {:?}",
                    installation.version, installation.path
                );
                installations.push(installation);
            }
        }
    }

    // Also check PATH
    if let Ok(output) = std::process::Command::new("java").arg("-version").output() {
        // java -version outputs to stderr
        let version_str = String::from_utf8_lossy(&output.stderr).to_string();
        if !version_str.is_empty() {
            if let Ok(java_path) = which_java() {
                let canonical = java_path.canonicalize().unwrap_or(java_path.clone());
                if !checked_paths.contains(&canonical) {
                    if let Some(installation) = probe_java(&java_path) {
                        installations.push(installation);
                    }
                }
            }
        }
    }

    // Sort by major version (newest first)
    installations.sort_by(|a, b| b.major_version.cmp(&a.major_version));
    installations
}

/// Find the best Java for a given major version requirement
pub fn find_java_for_version(required_major: u32) -> Option<JavaInstallation> {
    let installations = detect_java_installations();

    // Prefer exact match, then next higher version
    installations
        .iter()
        .find(|j| j.major_version == required_major && j.is_64bit)
        .or_else(|| {
            installations
                .iter()
                .find(|j| j.major_version >= required_major && j.is_64bit)
        })
        .or_else(|| {
            installations
                .iter()
                .find(|j| j.major_version >= required_major)
        })
        .cloned()
}

fn get_search_directories() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    #[cfg(target_os = "windows")]
    {
        if let Ok(program_files) = std::env::var("ProgramFiles") {
            dirs.push(PathBuf::from(&program_files).join("Java"));
            dirs.push(PathBuf::from(&program_files).join("Eclipse Adoptium"));
            dirs.push(PathBuf::from(&program_files).join("AdoptOpenJDK"));
            dirs.push(PathBuf::from(&program_files).join("Zulu"));
            dirs.push(PathBuf::from(&program_files).join("Microsoft"));
        }
        if let Ok(program_files) = std::env::var("ProgramFiles(x86)") {
            dirs.push(PathBuf::from(&program_files).join("Java"));
        }
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            dirs.push(
                PathBuf::from(&local_app_data)
                    .join("Programs")
                    .join("Eclipse Adoptium"),
            );
        }
    }

    #[cfg(target_os = "macos")]
    {
        dirs.push(PathBuf::from("/Library/Java/JavaVirtualMachines"));
        dirs.push(PathBuf::from("/System/Library/Java/JavaVirtualMachines"));
        if let Some(home) = dirs::home_dir() {
            dirs.push(home.join("Library/Java/JavaVirtualMachines"));
            dirs.push(home.join(".sdkman/candidates/java"));
        }
        dirs.push(
            PathBuf::from("/opt/homebrew/opt/openjdk/bin")
                .parent()
                .unwrap()
                .to_path_buf(),
        );
        dirs.push(PathBuf::from("/usr/local/opt/openjdk"));
        dirs.push(PathBuf::from("/opt/homebrew/Cellar/openjdk"));
    }

    #[cfg(target_os = "linux")]
    {
        dirs.push(PathBuf::from("/usr/lib/jvm"));
        dirs.push(PathBuf::from("/usr/lib64/jvm"));
        dirs.push(PathBuf::from("/usr/local/lib/jvm"));
        if let Some(home) = dirs::home_dir() {
            dirs.push(home.join(".sdkman/candidates/java"));
            dirs.push(home.join(".jdks"));
        }
    }

    // Our own Java dir
    dirs.push(crate::utils::paths::java_dir());

    dirs
}

fn find_java_binaries(dir: &PathBuf) -> Vec<PathBuf> {
    let mut binaries = Vec::new();
    let java_name = if cfg!(windows) { "java.exe" } else { "java" };

    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                // Check bin/java in subdirectory
                let bin_java = path.join("bin").join(java_name);
                if bin_java.exists() {
                    binaries.push(bin_java);
                }
                // Check Contents/Home/bin/java (macOS JDK bundles)
                let mac_java = path.join("Contents/Home/bin").join(java_name);
                if mac_java.exists() {
                    binaries.push(mac_java);
                }
                // Recurse one more level for version-named subdirs
                if let Ok(sub_entries) = std::fs::read_dir(&path) {
                    for sub_entry in sub_entries.flatten() {
                        let sub_path = sub_entry.path();
                        if sub_path.is_dir() {
                            let sub_bin = sub_path.join("bin").join(java_name);
                            if sub_bin.exists() {
                                binaries.push(sub_bin);
                            }
                            let sub_mac = sub_path.join("Contents/Home/bin").join(java_name);
                            if sub_mac.exists() {
                                binaries.push(sub_mac);
                            }
                        }
                    }
                }
            } else if path.file_name().map(|n| n == java_name).unwrap_or(false) {
                binaries.push(path);
            }
        }
    }

    binaries
}

fn probe_java(java_path: &PathBuf) -> Option<JavaInstallation> {
    let output = std::process::Command::new(java_path)
        .arg("-version")
        .output()
        .ok()?;

    let version_output = String::from_utf8_lossy(&output.stderr).to_string();
    if version_output.is_empty() {
        return None;
    }

    let version = parse_java_version(&version_output)?;
    let major = parse_major_version(&version);
    let is_64bit = version_output.contains("64-Bit");
    let vendor = parse_vendor(&version_output);

    Some(JavaInstallation {
        path: java_path.clone(),
        version,
        major_version: major,
        is_64bit,
        vendor,
    })
}

fn parse_java_version(output: &str) -> Option<String> {
    // Matches patterns like: openjdk version "17.0.1" or java version "1.8.0_292"
    let line = output.lines().next()?;
    let start = line.find('"')? + 1;
    let end = line.rfind('"')?;
    Some(line[start..end].to_string())
}

fn parse_major_version(version: &str) -> u32 {
    let parts: Vec<&str> = version.split('.').collect();
    if let Some(first) = parts.first() {
        let num: u32 = first.parse().unwrap_or(0);
        if num == 1 && parts.len() > 1 {
            // Old versioning: 1.8.0 -> major 8
            parts[1].parse().unwrap_or(8)
        } else {
            num
        }
    } else {
        0
    }
}

fn parse_vendor(output: &str) -> String {
    if output.contains("Eclipse Adoptium") || output.contains("Temurin") {
        "Eclipse Adoptium".to_string()
    } else if output.contains("Azul") || output.contains("Zulu") {
        "Azul Zulu".to_string()
    } else if output.contains("GraalVM") {
        "GraalVM".to_string()
    } else if output.contains("OpenJDK") {
        "OpenJDK".to_string()
    } else if output.contains("Oracle") {
        "Oracle".to_string()
    } else if output.contains("Microsoft") {
        "Microsoft".to_string()
    } else {
        "Unknown".to_string()
    }
}

fn which_java() -> Result<PathBuf> {
    #[cfg(unix)]
    {
        let output = std::process::Command::new("which").arg("java").output()?;
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(PathBuf::from(path))
    }
    #[cfg(windows)]
    {
        let output = std::process::Command::new("where").arg("java").output()?;
        let path = String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        Ok(PathBuf::from(path))
    }
}
