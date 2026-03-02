use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use tracing::info;

use super::libraries;
use super::rules::evaluate_feature_rules;
use super::version::VersionInfo;
use crate::core::auth::Account;
use crate::utils::paths;

/// Launch configuration
#[derive(Debug, Clone)]
pub struct LaunchConfig {
    pub version_info: VersionInfo,
    pub game_dir: PathBuf,
    pub java_path: PathBuf,
    pub memory_mb: u32,
    pub extra_jvm_args: Vec<String>,
    pub account: Account,
    pub resolution: Option<(u32, u32)>,
    pub natives_dir: PathBuf,
}

/// Build the full command line and launch Minecraft
pub fn launch_minecraft(config: &LaunchConfig) -> Result<std::process::Child> {
    let version = &config.version_info;

    // Build client jar path
    let client_jar = paths::versions_dir()
        .join(&version.id)
        .join(format!("{}.jar", version.id));

    // Build classpath
    let classpath = libraries::build_classpath(version, &client_jar);

    // Build natives dir
    std::fs::create_dir_all(&config.natives_dir)?;
    libraries::extract_natives(version, &config.natives_dir)?;

    // Build JVM arguments
    let mut args: Vec<String> = Vec::new();

    // Memory
    args.push(format!("-Xmx{}M", config.memory_mb));
    args.push(format!("-Xms{}M", config.memory_mb / 2));

    // Natives path
    args.push(format!(
        "-Djava.library.path={}",
        config.natives_dir.to_string_lossy()
    ));

    // Add JVM args from version JSON
    let replacement_map = build_replacement_map(config, &classpath);

    if let Some(ref arguments) = version.arguments {
        for arg in &arguments.jvm {
            process_argument(arg, &replacement_map, &mut args, &HashMap::new());
        }
    } else {
        // Legacy JVM args
        args.push(format!(
            "-Djava.library.path={}",
            config.natives_dir.to_string_lossy()
        ));
        args.push("-cp".to_string());
        args.push(classpath.clone());
    }

    // Extra JVM args from config
    args.extend(config.extra_jvm_args.clone());

    // Main class
    args.push(version.main_class.clone());

    // Game arguments
    if let Some(ref arguments) = version.arguments {
        for arg in &arguments.game {
            process_argument(arg, &replacement_map, &mut args, &HashMap::new());
        }
    } else if let Some(ref minecraft_args) = version.minecraft_arguments {
        // Legacy game arguments
        let replaced = replace_tokens(minecraft_args, &replacement_map);
        args.extend(replaced.split_whitespace().map(String::from));
    }

    info!(
        "Launching Minecraft {} with Java: {:?}",
        version.id, config.java_path
    );
    info!("Game directory: {:?}", config.game_dir);

    // Create game dir
    std::fs::create_dir_all(&config.game_dir)?;

    let child = Command::new(&config.java_path)
        .args(&args)
        .current_dir(&config.game_dir)
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .spawn()?;

    Ok(child)
}

fn build_replacement_map(config: &LaunchConfig, classpath: &str) -> HashMap<String, String> {
    let version = &config.version_info;
    let assets_dir = paths::assets_dir();
    let asset_index = version.assets.as_deref().unwrap_or(&version.id);

    let mut map = HashMap::new();

    // Standard replacements
    map.insert(
        "${auth_player_name}".to_string(),
        config.account.username.clone(),
    );
    map.insert("${version_name}".to_string(), version.id.clone());
    map.insert(
        "${game_directory}".to_string(),
        config.game_dir.to_string_lossy().to_string(),
    );
    map.insert(
        "${assets_root}".to_string(),
        assets_dir.to_string_lossy().to_string(),
    );
    map.insert(
        "${game_assets}".to_string(),
        assets_dir.to_string_lossy().to_string(),
    );
    map.insert("${assets_index_name}".to_string(), asset_index.to_string());
    map.insert("${auth_uuid}".to_string(), config.account.uuid.clone());
    map.insert(
        "${auth_access_token}".to_string(),
        config
            .account
            .access_token
            .clone()
            .unwrap_or_else(|| "0".to_string()),
    );
    map.insert(
        "${user_type}".to_string(),
        if config.account.is_microsoft {
            "msa".to_string()
        } else {
            "legacy".to_string()
        },
    );
    map.insert("${version_type}".to_string(), version.version_type.clone());
    map.insert("${user_properties}".to_string(), "{}".to_string());
    map.insert(
        "${auth_session}".to_string(),
        config
            .account
            .access_token
            .clone()
            .unwrap_or_else(|| "0".to_string()),
    );

    // JVM replacements
    map.insert(
        "${natives_directory}".to_string(),
        config.natives_dir.to_string_lossy().to_string(),
    );
    map.insert(
        "${launcher_name}".to_string(),
        "minecraft-rabbit".to_string(),
    );
    map.insert(
        "${launcher_version}".to_string(),
        env!("CARGO_PKG_VERSION").to_string(),
    );
    map.insert("${classpath}".to_string(), classpath.to_string());
    map.insert(
        "${classpath_separator}".to_string(),
        if cfg!(windows) {
            ";".to_string()
        } else {
            ":".to_string()
        },
    );
    map.insert(
        "${library_directory}".to_string(),
        paths::libraries_dir().to_string_lossy().to_string(),
    );

    // Resolution
    if let Some((w, h)) = config.resolution {
        map.insert("${resolution_width}".to_string(), w.to_string());
        map.insert("${resolution_height}".to_string(), h.to_string());
    }

    map
}

fn process_argument(
    arg: &serde_json::Value,
    replacements: &HashMap<String, String>,
    output: &mut Vec<String>,
    features: &HashMap<String, bool>,
) {
    match arg {
        serde_json::Value::String(s) => {
            output.push(replace_tokens(s, replacements));
        }
        serde_json::Value::Object(obj) => {
            // Conditional argument with rules
            if let Some(rules_val) = obj.get("rules") {
                if let Ok(rules) =
                    serde_json::from_value::<Vec<super::version::Rule>>(rules_val.clone())
                {
                    if !evaluate_feature_rules(&rules, features) {
                        return;
                    }
                }
            }

            if let Some(value) = obj.get("value") {
                match value {
                    serde_json::Value::String(s) => {
                        output.push(replace_tokens(s, replacements));
                    }
                    serde_json::Value::Array(arr) => {
                        for v in arr {
                            if let serde_json::Value::String(s) = v {
                                output.push(replace_tokens(s, replacements));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

fn replace_tokens(input: &str, replacements: &HashMap<String, String>) -> String {
    let mut result = input.to_string();
    for (key, value) in replacements {
        result = result.replace(key, value);
    }
    result
}
