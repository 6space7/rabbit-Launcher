# Minecraft Rabbit

A feature-rich, open-source Minecraft launcher built with Rust and egui. Fast, lightweight, and designed with a sleek dark UI.

![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange)
![License](https://img.shields.io/badge/license-MIT-blue)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)

---

## Features

- **Native Desktop App** — Built with egui/eframe. No Electron, no web views. Just a fast, native GUI with a custom dark theme and green accent palette.
- **Instance Management** — Create, configure, and launch isolated Minecraft instances, each with their own mods, saves, resource packs, and configs.
- **Mod Loader Support** — Install and manage Fabric, Forge, NeoForge, and Quilt out of the box.
- **Mod Browser** — Search and install mods and resource packs directly from Modrinth and CurseForge without leaving the launcher.
- **Microsoft Authentication** — Sign in with your Microsoft account using the OAuth 2.0 device-code flow. Offline/cracked accounts also supported.
- **Automatic Java Management** — Detects installed Java runtimes. If the right version isn't found, it downloads the correct one from Adoptium (Eclipse Temurin) automatically.
- **Smart Downloads** — Parallel downloads with progress tracking, SHA1 verification, and intelligent caching. Already-downloaded files are skipped instantly.
- **Bundled Resource Pack** — Ships with a custom dark-themed Minecraft UI resource pack that matches the launcher's aesthetic. Auto-installed and auto-enabled on every instance.
- **Toast Notifications** — Non-blocking overlay notifications for success, error, warning, and info events.
- **Cross-Platform** — Runs on Windows, macOS, and Linux. Uses `rustls` for TLS (no system OpenSSL dependency).

---

## Screenshots

*Coming soon*

---

## Getting Started

### Prerequisites

- **Rust** — Install from [rustup.rs](https://rustup.rs). Requires a recent stable toolchain (1.75+).
- **A Minecraft account** — Microsoft account or offline mode.

### Build & Run

```bash
git clone https://github.com/your-username/minecraft-rabbit.git
cd minecraft-rabbit
cargo run --release
```

The first build will take a few minutes to compile all dependencies. Subsequent builds are fast.

### Configuration

On first launch, the app creates a data directory at the platform-standard location:

| Platform | Path |
|---|---|
| macOS | `~/Library/Application Support/minecraft-rabbit/` |
| Linux | `~/.local/share/minecraft-rabbit/` |
| Windows | `%APPDATA%\minecraft-rabbit\` |

All instances, configs, downloaded assets, and Java installations are stored there.

---

## Project Structure

```
minecraft-rabbit/
├── Cargo.toml                        # Dependencies and build config
├── assets/
│   └── minecraft-rabbit-pack.zip     # Bundled Minecraft resource pack
├── scripts/
│   └── generate_resource_pack.py     # Regenerate the resource pack textures
└── src/
    ├── main.rs                       # Entry point, window setup
    ├── app.rs                        # App state, async message handling
    ├── core/
    │   ├── config.rs                 # Persistent app configuration
    │   ├── download.rs               # Parallel download manager
    │   ├── instance.rs               # Instance CRUD and directory layout
    │   ├── java.rs                   # Java detection and auto-install
    │   ├── auth/                     # Microsoft OAuth + offline auth
    │   ├── minecraft/                # Version manifest, assets, libraries, launch
    │   ├── modloaders/               # Fabric, Forge, NeoForge, Quilt
    │   └── mods/                     # Modrinth, CurseForge, resource packs, worlds
    ├── ui/
    │   ├── theme.rs                  # Color palette, spacing, button styles
    │   ├── components.rs             # Reusable UI components
    │   ├── sidebar.rs                # Navigation sidebar
    │   ├── toast.rs                  # Toast notification system
    │   ├── home.rs                   # Home screen
    │   ├── instances.rs              # Instance list
    │   ├── instance_create.rs        # New instance form
    │   ├── instance_detail.rs        # Instance management (mods, packs, worlds)
    │   ├── mods_browser.rs           # Mod/resource pack search and install
    │   ├── accounts.rs               # Account management
    │   └── settings.rs               # App settings
    └── utils/
        ├── paths.rs                  # Platform data directory helpers
        └── hash.rs                   # SHA1/SHA256 hashing
```

---

## Contributing

Minecraft Rabbit is open source and contributions are welcome. Whether it's a bug fix, new feature, UI improvement, or documentation — all contributions are appreciated.

### How to Contribute

1. **Fork** the repository
2. **Create a branch** for your feature or fix:
   ```bash
   git checkout -b feature/your-feature-name
   ```
3. **Make your changes** — follow the existing code style and conventions
4. **Test your changes** — make sure the project builds with no new errors:
   ```bash
   cargo build
   ```
5. **Commit** with a clear message describing what you changed and why
6. **Push** to your fork and open a **Pull Request**

### Guidelines

- **Rust edition 2021** — the project uses `edition = "2021"` in Cargo.toml.
- **egui 0.29** — use `Margin::same(f32)` (not integers), and `ui.add_enabled_ui()` instead of the deprecated `ui.set_enabled()`.
- **Async pattern** — long-running operations (network, disk I/O) run on the tokio runtime and communicate with the synchronous egui UI through `std::sync::mpsc` channels using the `AppMessage` enum.
- **No unwrap in production paths** — use `anyhow::Result` and proper error handling.
- **Keep the UI consistent** — use the color constants and component functions from `ui/theme.rs` and `ui/components.rs`.

### Areas Where Help is Needed

- **Shader pack support** — adding a shader pack manager
- **Modpack import/export** — support for `.mrpack` (Modrinth) and CurseForge modpack formats
- **Skin viewer** — display player skins in the account section
- **Auto-updater** — check for and apply launcher updates
- **Localization/i18n** — translations for different languages
- **Testing** — unit tests, integration tests, and CI setup
- **Packaging** — installers for Windows (.msi), macOS (.dmg), and Linux (.deb, .AppImage)
- **Accessibility** — keyboard navigation and screen reader improvements

### Reporting Issues

Found a bug or have a feature request? [Open an issue](https://github.com/your-username/minecraft-rabbit/issues) with a clear description and steps to reproduce.

---

## Tech Stack

| Component | Technology |
|---|---|
| Language | Rust (2021 edition) |
| GUI Framework | egui / eframe 0.29 |
| Async Runtime | Tokio |
| HTTP Client | Reqwest (rustls-tls) |
| Serialization | Serde / serde_json |
| Authentication | OAuth2 (Microsoft device-code flow) |
| Archive Handling | zip, flate2, tar |
| Hashing | sha1, sha2, hex |
| Logging | tracing / tracing-subscriber |

---

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.

---

## Disclaimer

Minecraft Rabbit is not an official Minecraft product. It is not approved by or associated with Mojang Studios or Microsoft. "Minecraft" is a trademark of Mojang Studios.
