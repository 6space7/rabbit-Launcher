use crate::app::App;
use crate::ui::components::*;
use crate::ui::theme::*;

pub fn draw(ui: &mut egui::Ui, app: &mut App) {
    page_header(ui, "Settings", "Configure your launcher preferences");
    ui.add_space(SECTION_SPACING);

    egui::ScrollArea::vertical().show(ui, |ui| {
        // ── Java Settings ──────────────────────────────────────────────
        card_frame(ui, |ui| {
            section_header(ui, "Java Runtime");

            ui.label(
                egui::RichText::new("Default Java Path")
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(2.0);
            let java_str = app
                .config
                .java_path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "(Auto-detect)".to_string());

            egui::Frame::none()
                .fill(BG_INPUT)
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(&java_str)
                            .size(13.0)
                            .color(TEXT_PRIMARY),
                    );
                });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(secondary_button("Auto-detect")).clicked() {
                    app.config.java_path = None;
                    app.detect_java();
                }
                if ui.add(secondary_button("Refresh")).clicked() {
                    app.detect_java();
                }
            });

            ui.add_space(12.0);
            ui.label(
                egui::RichText::new("Detected Installations")
                    .size(13.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(4.0);

            if app.java_installations.is_empty() {
                ui.label(
                    egui::RichText::new("No Java installations found")
                        .size(12.0)
                        .color(ACCENT_RED),
                );
            } else {
                let installations = app.java_installations.clone();
                for java in &installations {
                    egui::Frame::none()
                        .fill(BG_ELEVATED)
                        .rounding(egui::Rounding::same(6.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                color_dot(ui, ACCENT_GREEN);
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Java {} ({}{}) - {}",
                                        java.major_version,
                                        java.vendor,
                                        if java.is_64bit { " 64-bit" } else { " 32-bit" },
                                        java.path.display()
                                    ))
                                    .size(12.0)
                                    .color(TEXT_PRIMARY),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    egui::RichText::new("Use")
                                                        .size(11.0)
                                                        .color(ACCENT_GREEN),
                                                )
                                                .fill(ACCENT_GREEN.linear_multiply(0.1))
                                                .rounding(egui::Rounding::same(4.0))
                                                .min_size(egui::Vec2::new(44.0, 22.0)),
                                            )
                                            .clicked()
                                        {
                                            app.config.java_path = Some(java.path.clone());
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(2.0);
                }
            }

            ui.add_space(12.0);

            // Separator
            let sep_rect = ui.allocate_space(egui::Vec2::new(ui.available_width(), 1.0));
            ui.painter()
                .rect_filled(sep_rect.1, egui::Rounding::ZERO, BORDER_SUBTLE);
            ui.add_space(10.0);

            ui.label(
                egui::RichText::new("Install Java (Eclipse Temurin)")
                    .size(13.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new(
                    "Download and install Java runtimes automatically from Adoptium",
                )
                .size(11.0)
                .color(TEXT_MUTED),
            );
            ui.add_space(6.0);

            if app.installing_java {
                let status = app
                    .java_install_status
                    .as_deref()
                    .unwrap_or("Installing...");
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(egui::RichText::new(status).size(12.0).color(ACCENT_ORANGE));
                });
            } else {
                ui.horizontal(|ui| {
                    let mut install_version: Option<u32> = None;
                    for ver in [8, 17, 21] {
                        if ui.add(accent_button(&format!("Java {}", ver))).clicked() {
                            install_version = Some(ver);
                        }
                    }
                    if let Some(ver) = install_version {
                        app.install_java(ver);
                    }
                });
            }
        });
        ui.add_space(CARD_SPACING);

        // ── Memory Settings ────────────────────────────────────────────
        card_frame(ui, |ui| {
            section_header(ui, "Default Memory");
            ui.label(
                egui::RichText::new("Memory allocated to new instances by default")
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(&mut app.config.default_memory_mb, 512..=16384)
                        .suffix(" MB")
                        .step_by(256.0),
                );
                status_badge(
                    ui,
                    &format!("{:.1} GB", app.config.default_memory_mb as f64 / 1024.0),
                    ACCENT_BLUE,
                );
            });
        });
        ui.add_space(CARD_SPACING);

        // ── Download Settings ──────────────────────────────────────────
        card_frame(ui, |ui| {
            section_header(ui, "Downloads");
            ui.label(
                egui::RichText::new("Maximum parallel downloads for assets and libraries")
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Concurrent downloads:")
                        .color(TEXT_SECONDARY)
                        .size(13.0),
                );
                ui.add(egui::Slider::new(
                    &mut app.config.max_concurrent_downloads,
                    1..=20,
                ));
            });
        });
        ui.add_space(CARD_SPACING);

        // ── CurseForge API Key ─────────────────────────────────────────
        card_frame(ui, |ui| {
            section_header(ui, "CurseForge API");
            ui.label(
                egui::RichText::new("Required for searching and downloading CurseForge mods")
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(6.0);
            let mut key = app.config.curseforge_api_key.clone().unwrap_or_default();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut key)
                        .hint_text(
                            egui::RichText::new("Enter your CurseForge API key").color(TEXT_MUTED),
                        )
                        .desired_width(ui.available_width().min(420.0))
                        .password(true)
                        .margin(egui::Margin::symmetric(10.0, 8.0)),
                )
                .changed()
            {
                app.config.curseforge_api_key = if key.is_empty() { None } else { Some(key) };
            }
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new("Get your key at https://console.curseforge.com")
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
        });
        ui.add_space(CARD_SPACING);

        // ── JVM Arguments ──────────────────────────────────────────────
        card_frame(ui, |ui| {
            section_header(ui, "Default JVM Arguments");
            ui.label(
                egui::RichText::new("One argument per line. Applied to all new instances.")
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(6.0);
            let mut args_str = app.config.default_jvm_args.join("\n");
            if ui
                .add(
                    egui::TextEdit::multiline(&mut args_str)
                        .desired_rows(5)
                        .desired_width(ui.available_width())
                        .font(egui::TextStyle::Monospace),
                )
                .changed()
            {
                app.config.default_jvm_args = args_str
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
            }
        });
        ui.add_space(CARD_SPACING);

        // ── Behavior ───────────────────────────────────────────────────
        card_frame(ui, |ui| {
            section_header(ui, "Behavior");
            ui.checkbox(
                &mut app.config.close_on_launch,
                egui::RichText::new("Close launcher when game starts")
                    .size(13.0)
                    .color(TEXT_PRIMARY),
            );
            ui.checkbox(
                &mut app.config.check_mod_updates,
                egui::RichText::new("Check for mod updates on startup")
                    .size(13.0)
                    .color(TEXT_PRIMARY),
            );
        });
        ui.add_space(CARD_SPACING);

        // ── Data Locations ─────────────────────────────────────────────
        card_frame(ui, |ui| {
            section_header(ui, "Data Locations");
            info_row(
                ui,
                "Data:",
                &crate::utils::paths::data_dir().to_string_lossy(),
            );
            info_row(
                ui,
                "Instances:",
                &crate::utils::paths::instances_dir().to_string_lossy(),
            );
            info_row(
                ui,
                "Libraries:",
                &crate::utils::paths::libraries_dir().to_string_lossy(),
            );
            info_row(
                ui,
                "Backups:",
                &crate::utils::paths::backups_dir().to_string_lossy(),
            );

            ui.add_space(8.0);
            if ui.add(secondary_button("Open Data Folder")).clicked() {
                let _ = open::that(crate::utils::paths::data_dir());
            }
        });
        ui.add_space(SECTION_SPACING);

        // ── Save Button ────────────────────────────────────────────────
        ui.vertical_centered(|ui| {
            if ui.add(primary_button("  Save Settings  ")).clicked() {
                match app.config.save() {
                    Ok(_) => app.toasts.success("Settings saved!"),
                    Err(e) => app.toasts.error(format!("Failed to save: {}", e)),
                }
            }
        });
        ui.add_space(SECTION_SPACING);

        // ── About ──────────────────────────────────────────────────────
        card_frame(ui, |ui| {
            section_header(ui, "About");
            ui.horizontal(|ui| {
                icon_circle(ui, 36.0, "R", ACCENT_GREEN, ACCENT_GREEN);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Minecraft Rabbit")
                            .size(18.0)
                            .strong()
                            .color(ACCENT_GREEN),
                    );
                    ui.label(
                        egui::RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION")))
                            .size(12.0)
                            .color(TEXT_SECONDARY),
                    );
                });
            });
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("A feature-rich Minecraft launcher built with Rust & egui")
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                status_badge(ui, "Fabric", ACCENT_GREEN);
                status_badge(ui, "Forge", ACCENT_ORANGE);
                status_badge(ui, "NeoForge", ACCENT_RED);
                status_badge(ui, "Quilt", ACCENT_PURPLE);
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                status_badge(ui, "Modrinth", ACCENT_GREEN);
                status_badge(ui, "CurseForge", ACCENT_ORANGE);
            });
        });
        ui.add_space(SECTION_SPACING);
    });
}
