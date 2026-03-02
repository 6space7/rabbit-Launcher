use std::sync::mpsc;
use tokio::runtime::Runtime;
use tracing::info;

use crate::core::auth::{Account, AccountStore};
use crate::core::auth::microsoft::DeviceCodeResponse;
use crate::core::config::AppConfig;
use crate::core::download::DownloadProgress;
use crate::core::instance::{Instance, InstanceList, ModLoader};
use crate::core::java::JavaInstallation;
use crate::core::minecraft::version::VersionManifest;
use crate::core::modloaders::LoaderVersion;
use crate::core::mods::{ModSearchResult, ModSource, ModVersion};
use crate::ui::instance_create::CreateInstanceState;
use crate::ui::instance_detail::DetailTab;
use crate::ui::theme::BG_BASE;
use crate::ui::mods_browser::{ModContentType, ModSearchSource};
use crate::ui::toast::ToastManager;

/// Main application state
pub struct App {
    // Runtime
    pub rt: Runtime,
    pub http_client: reqwest::Client,

    // Navigation
    pub current_view: View,
    pub selected_instance: Option<String>,
    pub detail_tab: DetailTab,

    // Data
    pub config: AppConfig,
    pub instances: InstanceList,
    pub account_store: AccountStore,
    pub active_account: Option<Account>,
    pub version_manifest: Option<VersionManifest>,
    pub java_installations: Vec<JavaInstallation>,

    // Instance creation
    pub create_instance_state: CreateInstanceState,
    pub loader_versions: Vec<LoaderVersion>,
    pub loading_loader_versions: bool,

    // Mod browser
    pub mod_search_query: String,
    pub mod_search_source: ModSearchSource,
    pub mod_content_type: ModContentType,
    pub mod_search_results: Vec<ModSearchResult>,
    pub mod_search_total: u64,
    pub searching_mods: bool,
    pub selected_mod_id: Option<String>,
    pub selected_mod_source: Option<ModSource>,
    pub mod_versions: Vec<ModVersion>,
    pub loading_mod_versions: bool,

    // Downloads
    pub download_progress: Option<DownloadProgress>,
    pub download_rx: Option<tokio::sync::mpsc::UnboundedReceiver<DownloadProgress>>,

    // Auth
    pub ms_device_code: Option<DeviceCodeResponse>,
    pub show_offline_dialog: bool,
    pub offline_username: String,

    // Misc
    pub instance_search: String,

    // Toast notifications (replaces old status_message)
    pub toasts: ToastManager,

    // Java auto-install
    pub installing_java: bool,
    pub java_install_status: Option<String>,

    // Async message channels
    pub msg_tx: mpsc::Sender<AppMessage>,
    pub msg_rx: mpsc::Receiver<AppMessage>,

    // Theme applied
    pub theme_applied: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum View {
    Home,
    Instances,
    CreateInstance,
    InstanceDetail,
    ModsBrowser,
    Accounts,
    Settings,
}

/// Messages from async tasks back to the UI
pub enum AppMessage {
    VersionManifest(VersionManifest),
    LoaderVersions(Vec<LoaderVersion>),
    ModSearchResults(Vec<ModSearchResult>, u64),
    ModVersions(Vec<ModVersion>),
    InstanceCreated(String),
    AuthAccount(Account),
    DeviceCode(DeviceCodeResponse),
    ModInstalled(String),
    StatusMessage(String),
    Error(String),
    DownloadProgress(DownloadProgress),
    // Java auto-install messages
    JavaInstallStarted(u32),
    JavaInstallProgress(String),
    JavaInstallComplete(JavaInstallation),
    JavaInstallFailed(String),
}

impl App {
    pub fn new() -> Self {
        let rt = Runtime::new().expect("Failed to create tokio runtime");
        let http_client = reqwest::Client::builder()
            .user_agent("minecraft-rabbit/1.0.0")
            .build()
            .expect("Failed to create HTTP client");

        let config = AppConfig::load().unwrap_or_default();
        let instances = InstanceList::load().unwrap_or_default();
        let account_store = AccountStore::load().unwrap_or_default();
        let active_account = account_store.active_account().cloned();

        let java_installations = crate::core::java::detect_java_installations();

        let (msg_tx, msg_rx) = mpsc::channel();

        let mut toasts = ToastManager::default();
        toasts.info("Welcome to Minecraft Rabbit!");

        let mut app = Self {
            rt,
            http_client,
            current_view: View::Home,
            selected_instance: None,
            detail_tab: DetailTab::default(),
            config,
            instances,
            account_store,
            active_account,
            version_manifest: None,
            java_installations,
            create_instance_state: CreateInstanceState::default(),
            loader_versions: Vec::new(),
            loading_loader_versions: false,
            mod_search_query: String::new(),
            mod_search_source: ModSearchSource::default(),
            mod_content_type: ModContentType::default(),
            mod_search_results: Vec::new(),
            mod_search_total: 0,
            searching_mods: false,
            selected_mod_id: None,
            selected_mod_source: None,
            mod_versions: Vec::new(),
            loading_mod_versions: false,
            download_progress: None,
            download_rx: None,
            ms_device_code: None,
            show_offline_dialog: false,
            offline_username: String::new(),
            instance_search: String::new(),
            toasts,
            installing_java: false,
            java_install_status: None,
            msg_tx,
            msg_rx,
            theme_applied: false,
        };

        // Fetch version manifest on startup
        app.fetch_version_manifest();

        app
    }

    /// Process pending messages from async tasks
    pub fn process_messages(&mut self) {
        while let Ok(msg) = self.msg_rx.try_recv() {
            match msg {
                AppMessage::VersionManifest(manifest) => {
                    info!("Loaded {} versions", manifest.versions.len());
                    self.version_manifest = Some(manifest);
                    self.toasts.success("Version manifest loaded");
                }
                AppMessage::LoaderVersions(versions) => {
                    self.loader_versions = versions;
                    self.loading_loader_versions = false;
                }
                AppMessage::ModSearchResults(results, total) => {
                    self.mod_search_results = results;
                    self.mod_search_total = total;
                    self.searching_mods = false;
                }
                AppMessage::ModVersions(versions) => {
                    self.mod_versions = versions;
                    self.loading_mod_versions = false;
                }
                AppMessage::InstanceCreated(name) => {
                    self.toasts.success(format!("Instance '{}' created!", name));
                    self.current_view = View::Instances;
                    self.create_instance_state = CreateInstanceState::default();
                    self.instances = InstanceList::load().unwrap_or_default();
                }
                AppMessage::AuthAccount(account) => {
                    self.ms_device_code = None;
                    self.account_store.add_account(account.clone());
                    let _ = self.account_store.save();
                    self.active_account = Some(account.clone());
                    self.toasts.success(format!("Logged in as {}", account.username));
                }
                AppMessage::DeviceCode(code) => {
                    self.ms_device_code = Some(code);
                }
                AppMessage::ModInstalled(name) => {
                    self.toasts.success(format!("Installed: {}", name));
                }
                AppMessage::StatusMessage(msg) => {
                    self.toasts.info(msg);
                }
                AppMessage::Error(err) => {
                    self.toasts.error(err);
                    self.loading_loader_versions = false;
                    self.searching_mods = false;
                    self.loading_mod_versions = false;
                }
                AppMessage::DownloadProgress(progress) => {
                    if progress.completed >= progress.total {
                        self.download_progress = None;
                    } else {
                        self.download_progress = Some(progress);
                    }
                }
                AppMessage::JavaInstallStarted(version) => {
                    self.installing_java = true;
                    self.java_install_status = Some(format!("Installing Java {}...", version));
                }
                AppMessage::JavaInstallProgress(msg) => {
                    self.java_install_status = Some(msg);
                }
                AppMessage::JavaInstallComplete(installation) => {
                    self.installing_java = false;
                    self.java_install_status = None;
                    self.toasts.success(format!(
                        "Java {} installed successfully!",
                        installation.major_version
                    ));
                    // Re-detect all Java installations so the new one shows up
                    self.java_installations = crate::core::java::detect_java_installations();
                }
                AppMessage::JavaInstallFailed(err) => {
                    self.installing_java = false;
                    self.java_install_status = None;
                    self.toasts.error(format!("Java install failed: {}", err));
                }
            }
        }
    }

    pub fn fetch_version_manifest(&mut self) {
        let client = self.http_client.clone();
        let tx = self.msg_tx.clone();
        self.rt.spawn(async move {
            match VersionManifest::fetch(&client).await {
                Ok(manifest) => { let _ = tx.send(AppMessage::VersionManifest(manifest)); }
                Err(e) => { let _ = tx.send(AppMessage::Error(format!("Failed to fetch versions: {}", e))); }
            }
        });
    }

    pub fn fetch_loader_versions(&mut self, loader: &ModLoader, mc_version: &str) {
        self.loading_loader_versions = true;
        self.loader_versions.clear();

        let client = self.http_client.clone();
        let tx = self.msg_tx.clone();
        let loader = loader.clone();
        let mc_version = mc_version.to_string();

        self.rt.spawn(async move {
            let result = match loader {
                ModLoader::Fabric => {
                    crate::core::modloaders::fabric::get_loader_versions(&client, &mc_version).await
                }
                ModLoader::Quilt => {
                    crate::core::modloaders::quilt::get_loader_versions(&client, &mc_version).await
                }
                ModLoader::Forge => {
                    crate::core::modloaders::forge::get_loader_versions(&client, &mc_version).await
                }
                ModLoader::NeoForge => {
                    crate::core::modloaders::neoforge::get_loader_versions(&client, &mc_version).await
                }
                _ => Ok(Vec::new()),
            };

            match result {
                Ok(versions) => { let _ = tx.send(AppMessage::LoaderVersions(versions)); }
                Err(e) => { let _ = tx.send(AppMessage::Error(format!("Failed to fetch loader versions: {}", e))); }
            }
        });
    }

    pub fn create_instance(&mut self) {
        let state = self.create_instance_state.clone();

        let instance = Instance {
            name: state.name.clone(),
            minecraft_version: state.minecraft_version.clone(),
            mod_loader: state.mod_loader.clone(),
            mod_loader_version: if state.loader_version.is_empty() {
                None
            } else {
                Some(state.loader_version.clone())
            },
            memory_mb: Some(state.memory_mb),
            java_path: self.config.java_path.clone(),
            extra_jvm_args: Vec::new(),
            resolution: None,
            created_at: chrono::Utc::now(),
            last_played: None,
            play_time_seconds: 0,
            version_id: None,
            icon: None,
        };

        match self.instances.add(instance) {
            Ok(_) => {
                // If mod loader is not vanilla, install it
                if state.mod_loader != ModLoader::Vanilla && !state.loader_version.is_empty() {
                    let client = self.http_client.clone();
                    let tx = self.msg_tx.clone();
                    let mc_ver = state.minecraft_version.clone();
                    let loader_ver = state.loader_version.clone();
                    let loader = state.mod_loader.clone();
                    let java_path = self.config.java_path.clone()
                        .or_else(|| crate::core::java::find_java_for_version(17).map(|j| j.path));

                    // If no Java found and we need it for Forge/NeoForge, auto-install
                    if java_path.is_none() && matches!(state.mod_loader, ModLoader::Forge | ModLoader::NeoForge) {
                        self.toasts.warning("No Java found! Auto-installing Java 17 for mod loader installation...");
                        self.install_java(17);
                    }

                    let name = state.name.clone();

                    self.rt.spawn(async move {
                        let result = match loader {
                            ModLoader::Fabric => {
                                crate::core::modloaders::fabric::install(&client, &mc_ver, &loader_ver)
                                    .await.map(|v| v.id)
                            }
                            ModLoader::Quilt => {
                                crate::core::modloaders::quilt::install(&client, &mc_ver, &loader_ver)
                                    .await.map(|v| v.id)
                            }
                            ModLoader::Forge => {
                                if let Some(ref jp) = java_path {
                                    crate::core::modloaders::forge::install(&client, &mc_ver, &loader_ver, jp)
                                        .await.map(|v| v.id)
                                } else {
                                    Err(anyhow::anyhow!("No Java found for Forge installation"))
                                }
                            }
                            ModLoader::NeoForge => {
                                if let Some(ref jp) = java_path {
                                    crate::core::modloaders::neoforge::install(&client, &mc_ver, &loader_ver, jp)
                                        .await.map(|v| v.id)
                                } else {
                                    Err(anyhow::anyhow!("No Java found for NeoForge installation"))
                                }
                            }
                            _ => Ok(String::new()),
                        };

                        match result {
                            Ok(version_id) => {
                                let _ = tx.send(AppMessage::StatusMessage(
                                    format!("Mod loader installed: {}", version_id)
                                ));
                            }
                            Err(e) => {
                                let _ = tx.send(AppMessage::Error(format!("Loader install error: {}", e)));
                            }
                        }
                        let _ = tx.send(AppMessage::InstanceCreated(name));
                    });
                } else {
                    let _ = self.msg_tx.send(AppMessage::InstanceCreated(state.name));
                }
            }
            Err(e) => {
                self.toasts.error(format!("Failed to create instance: {}", e));
            }
        }
    }

    pub fn launch_instance(&mut self, name: &str) {
        let instance = match self.instances.get(name) {
            Some(i) => i.clone(),
            None => {
                self.toasts.error(format!("Instance '{}' not found", name));
                return;
            }
        };

        let account = match &self.active_account {
            Some(a) => a.clone(),
            None => {
                self.toasts.error("No account selected! Add an account first.");
                return;
            }
        };

        // Use the cached manifest instead of re-fetching from Mojang
        let cached_manifest = self.version_manifest.clone();

        let client = self.http_client.clone();
        let tx = self.msg_tx.clone();
        let config = self.config.clone();
        let explicit_java = instance.java_path.clone().or_else(|| config.java_path.clone());

        let memory_mb = instance.memory_mb.unwrap_or(config.default_memory_mb);
        let name_clone = name.to_string();

        // Update last played
        if let Some(inst) = self.instances.get_mut(name) {
            inst.last_played = Some(chrono::Utc::now());
            let _ = self.instances.save();
        }

        self.toasts.info(format!("Launching {}...", name));

        self.rt.spawn(async move {
            // 1. Get version info — use cached manifest, only fetch if not available
            let manifest = if let Some(m) = cached_manifest {
                m
            } else {
                let _ = tx.send(AppMessage::StatusMessage("Fetching version manifest...".to_string()));
                match crate::core::minecraft::version::VersionManifest::fetch(&client).await {
                    Ok(m) => m,
                    Err(e) => {
                        let _ = tx.send(AppMessage::Error(format!("Failed to fetch manifest: {}", e)));
                        return;
                    }
                }
            };

            let mc_version = &instance.minecraft_version;
            let version_entry = match manifest.get_version(mc_version) {
                Some(v) => v.clone(),
                None => {
                    let _ = tx.send(AppMessage::Error(format!("Version {} not found", mc_version)));
                    return;
                }
            };

            // Try to load VersionInfo from local cache first
            let version_json_cache = crate::utils::paths::versions_dir()
                .join(mc_version)
                .join(format!("{}.json", mc_version));

            let mut version_info = if version_json_cache.exists() {
                match crate::core::minecraft::version::VersionInfo::load_from_file(&version_json_cache) {
                    Ok(v) => v,
                    Err(_) => {
                        // Cache corrupted, re-fetch
                        match crate::core::minecraft::version::VersionInfo::fetch(&client, &version_entry.url).await {
                            Ok(v) => {
                                let _ = v.save_to_file(&version_json_cache);
                                v
                            }
                            Err(e) => {
                                let _ = tx.send(AppMessage::Error(format!("Failed to fetch version info: {}", e)));
                                return;
                            }
                        }
                    }
                }
            } else {
                let _ = tx.send(AppMessage::StatusMessage("Fetching version info...".to_string()));
                match crate::core::minecraft::version::VersionInfo::fetch(&client, &version_entry.url).await {
                    Ok(v) => {
                        // Cache to disk for next launch
                        let _ = v.save_to_file(&version_json_cache);
                        v
                    }
                    Err(e) => {
                        let _ = tx.send(AppMessage::Error(format!("Failed to fetch version info: {}", e)));
                        return;
                    }
                }
            };

            // Check for mod loader version JSON
            if let Some(ref version_id) = instance.version_id {
                let version_json_path = crate::utils::paths::versions_dir()
                    .join(version_id)
                    .join(format!("{}.json", version_id));
                if version_json_path.exists() {
                    if let Ok(loader_version) = crate::core::minecraft::version::VersionInfo::load_from_file(&version_json_path) {
                        let mut merged = loader_version;
                        merged.merge_parent(&version_info);
                        version_info = merged;
                    }
                }
            }

            // 2. Resolve Java — use the version JSON to determine the correct major version
            let required_java = version_info.required_java_version();
            let java_path = if let Some(explicit) = explicit_java {
                explicit
            } else {
                // Try to find an already-installed Java that matches
                match crate::core::java::find_java_for_version(required_java) {
                    Some(j) => {
                        let _ = tx.send(AppMessage::StatusMessage(format!(
                            "Using Java {} ({})",
                            j.major_version, j.vendor
                        )));
                        j.path
                    }
                    None => {
                        // Auto-download the correct Java version
                        let _ = tx.send(AppMessage::StatusMessage(format!(
                            "Java {} required but not found. Installing automatically...",
                            required_java
                        )));
                        let _ = tx.send(AppMessage::JavaInstallStarted(required_java));

                        let (progress_tx, progress_rx) = std::sync::mpsc::channel();
                        let tx_fwd = tx.clone();
                        let _fwd = std::thread::spawn(move || {
                            while let Ok(p) = progress_rx.recv() {
                                match p {
                                    crate::core::java::JavaInstallProgress::Status(msg) => {
                                        let _ = tx_fwd.send(AppMessage::JavaInstallProgress(msg));
                                    }
                                    crate::core::java::JavaInstallProgress::Progress(_pct, msg) => {
                                        let _ = tx_fwd.send(AppMessage::JavaInstallProgress(msg));
                                    }
                                }
                            }
                        });

                        match crate::core::java::download_java(&client, required_java, progress_tx).await {
                            Ok(installation) => {
                                let _ = tx.send(AppMessage::JavaInstallComplete(installation.clone()));
                                installation.path
                            }
                            Err(e) => {
                                let _ = tx.send(AppMessage::JavaInstallFailed(format!("{}", e)));
                                let _ = tx.send(AppMessage::Error(format!(
                                    "Cannot launch: failed to install Java {}: {}",
                                    required_java, e
                                )));
                                return;
                            }
                        }
                    }
                }
            };

            // 3. Check client JAR
            if let Some(ref downloads) = version_info.downloads {
                if let Some(ref client_download) = downloads.client {
                    let client_jar = crate::utils::paths::versions_dir()
                        .join(&version_info.id)
                        .join(format!("{}.jar", version_info.id));

                    let item = crate::core::download::DownloadItem {
                        url: client_download.url.clone(),
                        path: client_jar,
                        sha1: Some(client_download.sha1.clone()),
                        size: Some(client_download.size),
                        display_name: "client.jar".to_string(),
                    };
                    let _ = crate::core::download::download_file(&client, &item).await;
                }
            }

            // 4. Verify libraries — pre-filter to only download missing ones
            let lib_items = crate::core::minecraft::libraries::resolve_libraries(&version_info);
            let (lib_needed, lib_skipped) = crate::core::download::filter_needed(lib_items);

            if !lib_needed.is_empty() {
                let _ = tx.send(AppMessage::StatusMessage(
                    format!("Downloading {} libraries ({} cached)...", lib_needed.len(), lib_skipped)
                ));
                let (progress_tx, mut progress_rx) = tokio::sync::mpsc::unbounded_channel();
                let tx2 = tx.clone();

                tokio::spawn(async move {
                    while let Some(progress) = progress_rx.recv().await {
                        let _ = tx2.send(AppMessage::DownloadProgress(progress));
                    }
                });

                let _ = crate::core::download::download_files(
                    &client,
                    lib_needed,
                    10,
                    Some(progress_tx),
                ).await;
            }

            // 5. Verify assets — pre-filter to only download missing ones
            if let Some(ref asset_index_info) = version_info.asset_index {
                match crate::core::minecraft::assets::download_asset_index(
                    &client,
                    &asset_index_info.id,
                    &asset_index_info.url,
                    &asset_index_info.sha1,
                ).await {
                    Ok(asset_index) => {
                        let asset_items = asset_index.to_download_items();
                        let (assets_needed, assets_skipped) = crate::core::download::filter_needed(asset_items);

                        if !assets_needed.is_empty() {
                            let _ = tx.send(AppMessage::StatusMessage(
                                format!("Downloading {} assets ({} cached)...", assets_needed.len(), assets_skipped)
                            ));
                            let (progress_tx2, mut progress_rx2) = tokio::sync::mpsc::unbounded_channel();
                            let tx3 = tx.clone();

                            tokio::spawn(async move {
                                while let Some(progress) = progress_rx2.recv().await {
                                    let _ = tx3.send(AppMessage::DownloadProgress(progress));
                                }
                            });

                            let _ = crate::core::download::download_files(
                                &client,
                                assets_needed,
                                10,
                                Some(progress_tx2),
                            ).await;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(AppMessage::Error(format!("Failed to download assets: {}", e)));
                        return;
                    }
                }
            }

            // 6. Ensure bundled resource pack is installed and enabled
            if let Err(e) = instance.ensure_bundled_resource_pack() {
                let _ = tx.send(AppMessage::StatusMessage(format!("Warning: Could not install resource pack: {}", e)));
            }

            // 7. Launch!
            let _ = tx.send(AppMessage::StatusMessage(format!("Launching {}...", name_clone)));

            let launch_config = crate::core::minecraft::launch::LaunchConfig {
                version_info,
                game_dir: instance.game_dir(),
                java_path,
                memory_mb: memory_mb,
                extra_jvm_args: instance.extra_jvm_args.clone(),
                account,
                resolution: instance.resolution,
                natives_dir: instance.natives_dir(),
            };

            match crate::core::minecraft::launch::launch_minecraft(&launch_config) {
                Ok(mut child) => {
                    let pid = child.id();
                    let _ = tx.send(AppMessage::StatusMessage(format!("{} is running! (PID: {})", name_clone, pid)));

                    // Monitor the child process in background
                    let tx_monitor = tx.clone();
                    let name_for_monitor = name_clone.clone();
                    std::thread::spawn(move || {
                        match child.wait() {
                            Ok(status) => {
                                if status.success() {
                                    let _ = tx_monitor.send(AppMessage::StatusMessage(
                                        format!("{} closed normally.", name_for_monitor)
                                    ));
                                } else {
                                    let _ = tx_monitor.send(AppMessage::Error(
                                        format!("{} exited with code: {}", name_for_monitor, status)
                                    ));
                                }
                            }
                            Err(e) => {
                                let _ = tx_monitor.send(AppMessage::Error(
                                    format!("Error waiting for {}: {}", name_for_monitor, e)
                                ));
                            }
                        }
                    });
                }
                Err(e) => {
                    let _ = tx.send(AppMessage::Error(format!("Failed to launch: {}", e)));
                }
            }
        });
    }

    pub fn delete_instance(&mut self, name: &str) {
        match self.instances.remove(name) {
            Ok(_) => {
                self.toasts.success(format!("Instance '{}' deleted", name));
            }
            Err(e) => {
                self.toasts.error(format!("Failed to delete: {}", e));
            }
        }
    }

    pub fn detect_java(&mut self) {
        self.java_installations = crate::core::java::detect_java_installations();
        self.toasts.info(format!("Found {} Java installations", self.java_installations.len()));
    }

    /// Download and install a Java runtime from Adoptium (Eclipse Temurin)
    pub fn install_java(&mut self, major_version: u32) {
        if self.installing_java {
            self.toasts.warning("A Java installation is already in progress");
            return;
        }

        self.installing_java = true;
        self.java_install_status = Some(format!("Starting Java {} install...", major_version));

        let client = self.http_client.clone();
        let tx = self.msg_tx.clone();

        let _ = tx.send(AppMessage::JavaInstallStarted(major_version));

        self.rt.spawn(async move {
            // Create a sync channel to receive progress from the download function
            let (progress_tx, progress_rx) = std::sync::mpsc::channel();

            // Spawn a thread to forward progress updates to the UI
            let tx_progress = tx.clone();
            let _forward_handle = std::thread::spawn(move || {
                while let Ok(progress) = progress_rx.recv() {
                    match progress {
                        crate::core::java::JavaInstallProgress::Status(msg) => {
                            let _ = tx_progress.send(AppMessage::JavaInstallProgress(msg));
                        }
                        crate::core::java::JavaInstallProgress::Progress(_pct, msg) => {
                            let _ = tx_progress.send(AppMessage::JavaInstallProgress(msg));
                        }
                    }
                }
            });

            match crate::core::java::download_java(&client, major_version, progress_tx).await {
                Ok(installation) => {
                    let _ = tx.send(AppMessage::JavaInstallComplete(installation));
                }
                Err(e) => {
                    let _ = tx.send(AppMessage::JavaInstallFailed(format!("{}", e)));
                }
            }
        });
    }

    pub fn search_mods(&mut self) {
        if self.mod_search_query.is_empty() {
            return;
        }

        self.searching_mods = true;
        self.mod_search_results.clear();

        let client = self.http_client.clone();
        let tx = self.msg_tx.clone();
        let query = self.mod_search_query.clone();
        let source = self.mod_search_source.clone();
        let content_type = self.mod_content_type.clone();
        let cf_key = self.config.curseforge_api_key.clone();

        let mc_version = self.selected_instance
            .as_ref()
            .and_then(|name| self.instances.get(name))
            .map(|i| i.minecraft_version.clone());

        let loader = self.selected_instance
            .as_ref()
            .and_then(|name| self.instances.get(name))
            .map(|i| match i.mod_loader {
                ModLoader::Fabric => "fabric",
                ModLoader::Forge => "forge",
                ModLoader::NeoForge => "neoforge",
                ModLoader::Quilt => "quilt",
                ModLoader::Vanilla => "",
            })
            .and_then(|l| if l.is_empty() { None } else { Some(l.to_string()) });

        self.rt.spawn(async move {
            let result = match (source, content_type) {
                (ModSearchSource::Modrinth, ModContentType::Mods) => {
                    crate::core::mods::modrinth::search_mods(
                        &client,
                        &query,
                        mc_version.as_deref(),
                        loader.as_deref(),
                        0,
                        20,
                    ).await
                }
                (ModSearchSource::Modrinth, ModContentType::ResourcePacks) => {
                    crate::core::mods::modrinth::search_resource_packs(
                        &client,
                        &query,
                        mc_version.as_deref(),
                        0,
                        20,
                    ).await
                }
                (ModSearchSource::CurseForge, ModContentType::Mods) => {
                    if let Some(ref key) = cf_key {
                        crate::core::mods::curseforge::search_mods(
                            &client,
                            key,
                            &query,
                            mc_version.as_deref(),
                            loader.as_deref(),
                            0,
                            20,
                        ).await
                    } else {
                        Err(anyhow::anyhow!("CurseForge API key not configured. Set it in Settings."))
                    }
                }
                (ModSearchSource::CurseForge, ModContentType::ResourcePacks) => {
                    if let Some(ref key) = cf_key {
                        crate::core::mods::curseforge::search_resource_packs(
                            &client,
                            key,
                            &query,
                            mc_version.as_deref(),
                            0,
                            20,
                        ).await
                    } else {
                        Err(anyhow::anyhow!("CurseForge API key not configured. Set it in Settings."))
                    }
                }
            };

            match result {
                Ok((results, total)) => {
                    let _ = tx.send(AppMessage::ModSearchResults(results, total));
                }
                Err(e) => {
                    let _ = tx.send(AppMessage::Error(format!("Search failed: {}", e)));
                }
            }
        });
    }

    pub fn fetch_mod_versions(&mut self) {
        let mod_id = match &self.selected_mod_id {
            Some(id) => id.clone(),
            None => return,
        };
        let source = match &self.selected_mod_source {
            Some(s) => s.clone(),
            None => return,
        };

        self.loading_mod_versions = true;
        self.mod_versions.clear();

        let client = self.http_client.clone();
        let tx = self.msg_tx.clone();
        let cf_key = self.config.curseforge_api_key.clone();

        let mc_version = self.selected_instance
            .as_ref()
            .and_then(|name| self.instances.get(name))
            .map(|i| i.minecraft_version.clone());

        let loader = self.selected_instance
            .as_ref()
            .and_then(|name| self.instances.get(name))
            .map(|i| match i.mod_loader {
                ModLoader::Fabric => "fabric",
                ModLoader::Forge => "forge",
                ModLoader::NeoForge => "neoforge",
                ModLoader::Quilt => "quilt",
                ModLoader::Vanilla => "",
            })
            .and_then(|l| if l.is_empty() { None } else { Some(l.to_string()) });

        self.rt.spawn(async move {
            let result = match source {
                ModSource::Modrinth => {
                    crate::core::mods::modrinth::get_project_versions(
                        &client,
                        &mod_id,
                        mc_version.as_deref(),
                        loader.as_deref(),
                    ).await
                }
                ModSource::CurseForge => {
                    if let Some(ref key) = cf_key {
                        crate::core::mods::curseforge::get_mod_files(
                            &client,
                            key,
                            &mod_id,
                            mc_version.as_deref(),
                            loader.as_deref(),
                        ).await
                    } else {
                        Err(anyhow::anyhow!("CurseForge API key not configured"))
                    }
                }
            };

            match result {
                Ok(versions) => { let _ = tx.send(AppMessage::ModVersions(versions)); }
                Err(e) => { let _ = tx.send(AppMessage::Error(format!("Failed to fetch versions: {}", e))); }
            }
        });
    }

    pub fn install_mod_version(&mut self, version: ModVersion) {
        let instance_name = match &self.selected_instance {
            Some(name) => name.clone(),
            None => {
                self.toasts.error("No instance selected");
                return;
            }
        };

        let mods_dir = match self.instances.get(&instance_name) {
            Some(i) => i.mods_dir(),
            None => return,
        };

        let client = self.http_client.clone();
        let tx = self.msg_tx.clone();
        let cf_key = self.config.curseforge_api_key.clone();

        self.rt.spawn(async move {
            let result = match version.source {
                ModSource::Modrinth => {
                    crate::core::mods::modrinth::download_mod(&client, &version, &mods_dir).await
                }
                ModSource::CurseForge => {
                    if let Some(ref key) = cf_key {
                        crate::core::mods::curseforge::download_mod(&client, key, &version, &mods_dir).await
                    } else {
                        Err(anyhow::anyhow!("CurseForge API key not configured"))
                    }
                }
            };

            match result {
                Ok(path) => {
                    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    let _ = tx.send(AppMessage::ModInstalled(name));
                }
                Err(e) => {
                    let _ = tx.send(AppMessage::Error(format!("Install failed: {}", e)));
                }
            }
        });
    }

    pub fn start_microsoft_auth(&mut self) {
        let client = self.http_client.clone();
        let tx = self.msg_tx.clone();

        self.rt.spawn(async move {
            match crate::core::auth::microsoft::request_device_code(&client).await {
                Ok(code) => {
                    let device_code = code.device_code.clone();
                    let interval = code.interval;
                    let _ = tx.send(AppMessage::DeviceCode(code));

                    // Start polling
                    let tx2 = tx.clone();
                    match crate::core::auth::microsoft::poll_for_token(&client, &device_code, interval).await {
                        Ok(token) => {
                            match crate::core::auth::microsoft::complete_auth_flow(&client, &token).await {
                                Ok(account) => {
                                    let _ = tx2.send(AppMessage::AuthAccount(account));
                                }
                                Err(e) => {
                                    let _ = tx2.send(AppMessage::Error(format!("Auth failed: {}", e)));
                                }
                            }
                        }
                        Err(e) => {
                            let _ = tx2.send(AppMessage::Error(format!("Token polling failed: {}", e)));
                        }
                    }
                }
                Err(e) => {
                    let _ = tx.send(AppMessage::Error(format!("Failed to start auth: {}", e)));
                }
            }
        });
    }

    pub fn add_offline_account(&mut self) {
        let account = crate::core::auth::offline::create_offline_account(&self.offline_username);
        self.account_store.add_account(account.clone());
        let _ = self.account_store.save();
        self.active_account = Some(account.clone());
        self.show_offline_dialog = false;
        self.offline_username.clear();
        self.toasts.success(format!("Added offline account: {}", account.username));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Apply theme once
        if !self.theme_applied {
            crate::ui::theme::apply_theme(ctx);
            self.theme_applied = true;
        }

        // Process async messages
        self.process_messages();

        // Request continuous repaint for progress updates and toast animations
        if self.download_progress.is_some()
            || self.searching_mods
            || self.loading_loader_versions
            || self.loading_mod_versions
            || self.ms_device_code.is_some()
            || self.installing_java
            || self.toasts.has_active()
        {
            ctx.request_repaint();
        }

        // Sidebar (extracted module)
        crate::ui::sidebar::draw_sidebar(ctx, self);

        // Main content area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG_BASE)
                    .inner_margin(egui::Margin::same(20.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.current_view {
                        View::Home => crate::ui::home::draw(ui, self),
                        View::Instances => crate::ui::instances::draw(ui, self),
                        View::CreateInstance => crate::ui::instance_create::draw(ui, self),
                        View::InstanceDetail => crate::ui::instance_detail::draw(ui, self),
                        View::ModsBrowser => crate::ui::mods_browser::draw(ui, self),
                        View::Accounts => crate::ui::accounts::draw(ui, self),
                        View::Settings => crate::ui::settings::draw(ui, self),
                    }
                });
            });

        // Toast overlay (always on top)
        self.toasts.draw(ctx);
    }
}
