use crate::ui::components::*;
use crate::ui::theme::*;

pub fn draw(ui: &mut egui::Ui, app: &mut crate::app::App) {
    ui.vertical(|ui| {
        // Page header
        page_header(
            ui,
            "Welcome back",
            "Here's an overview of your launcher.",
        );
        ui.add_space(SECTION_SPACING);

        // Stats row
        ui.horizontal(|ui| {
            stat_display(
                ui,
                "Instances",
                &format!("{}", app.instances.instances.len()),
                ACCENT_BLUE,
            );
            stat_display(
                ui,
                "Java Runtimes",
                &format!("{}", app.java_installations.len()),
                if app.java_installations.is_empty() {
                    ACCENT_RED
                } else {
                    ACCENT_GREEN
                },
            );
            stat_display(
                ui,
                "MC Versions",
                &format!(
                    "{}",
                    app.version_manifest
                        .as_ref()
                        .map(|m| m.versions.len())
                        .unwrap_or(0)
                ),
                ACCENT_ORANGE,
            );
        });

        ui.add_space(SECTION_SPACING);

        // Java warning
        if app.java_installations.is_empty() && !app.installing_java {
            elevated_card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("!!")
                            .size(18.0)
                            .strong()
                            .color(ACCENT_RED),
                    );
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("No Java Installation Found")
                                .size(14.0)
                                .strong()
                                .color(ACCENT_RED),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new(
                                "Java is required to play Minecraft. Install it automatically below.",
                            )
                            .size(12.0)
                            .color(TEXT_SECONDARY),
                        );
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let mut install_version: Option<u32> = None;
                            if ui.add(primary_button("Install Java 17")).clicked() {
                                install_version = Some(17);
                            }
                            if ui.add(secondary_button("Java 21")).clicked() {
                                install_version = Some(21);
                            }
                            if ui.add(secondary_button("Java 8")).clicked() {
                                install_version = Some(8);
                            }
                            if let Some(ver) = install_version {
                                app.install_java(ver);
                            }
                        });
                    });
                });
            });
            ui.add_space(CARD_SPACING);
        }

        // Java install progress
        if app.installing_java {
            card_frame(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.add_space(8.0);
                    let status = app
                        .java_install_status
                        .as_deref()
                        .unwrap_or("Installing Java...");
                    ui.label(
                        egui::RichText::new(status)
                            .size(13.0)
                            .color(ACCENT_ORANGE),
                    );
                });
            });
            ui.add_space(CARD_SPACING);
        }

        // Active account
        card_frame(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(account) = &app.active_account {
                    let color = if account.is_microsoft {
                        ACCENT_BLUE
                    } else {
                        TEXT_SECONDARY
                    };
                    icon_circle(
                        ui,
                        36.0,
                        &account
                            .username
                            .chars()
                            .next()
                            .unwrap_or('?')
                            .to_uppercase()
                            .to_string(),
                        color,
                        color,
                    );
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(&account.username)
                                .size(15.0)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        let kind = if account.is_microsoft {
                            "Microsoft Account"
                        } else {
                            "Offline Account"
                        };
                        ui.label(
                            egui::RichText::new(kind)
                                .size(12.0)
                                .color(TEXT_SECONDARY),
                        );
                    });
                } else {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("No account selected")
                                .size(13.0)
                                .color(TEXT_SECONDARY),
                        );
                        ui.add_space(4.0);
                        if ui.add(primary_button("Add Account")).clicked() {
                            app.current_view = crate::app::View::Accounts;
                        }
                    });
                }
            });
        });

        ui.add_space(SECTION_SPACING);

        // Recent instances
        section_header(ui, "Recent Instances");

        if app.instances.instances.is_empty() {
            empty_state(
                ui,
                "[ ]",
                "No instances yet",
                "Create your first Minecraft instance to get started!",
            );
            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                if ui.add(primary_button("  + Create Instance  ")).clicked() {
                    app.current_view = crate::app::View::CreateInstance;
                }
            });
        } else {
            let mut to_launch: Option<String> = None;

            let mut sorted: Vec<_> = app.instances.instances.iter().collect();
            sorted.sort_by(|a, b| b.last_played.cmp(&a.last_played));

            for instance in sorted.iter().take(5) {
                card_frame(ui, |ui| {
                    ui.horizontal(|ui| {
                        let icon_text = instance
                            .name
                            .chars()
                            .next()
                            .unwrap_or('M')
                            .to_uppercase()
                            .to_string();
                        let loader_color = loader_accent_color(&instance.mod_loader);
                        icon_square(ui, 42.0, &icon_text, loader_color, loader_color);
                        ui.add_space(4.0);

                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(&instance.name)
                                    .size(14.0)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} | {}",
                                        instance.minecraft_version, instance.mod_loader
                                    ))
                                    .size(11.0)
                                    .color(TEXT_SECONDARY),
                                );
                                if let Some(ref last) = instance.last_played {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            " -  {}",
                                            last.format("%Y-%m-%d")
                                        ))
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                    );
                                }
                            });
                        });

                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui.add(primary_button("Play")).clicked() {
                                    to_launch = Some(instance.name.clone());
                                }
                            },
                        );
                    });
                });
                ui.add_space(CARD_SPACING);
            }

            if let Some(name) = to_launch {
                app.launch_instance(&name);
            }
        }

        // Download progress
        if let Some(ref progress) = app.download_progress {
            ui.add_space(SECTION_SPACING);
            section_header(ui, "Downloads");
            card_frame(ui, |ui| {
                let pct = if progress.total > 0 {
                    progress.completed as f32 / progress.total as f32
                } else {
                    0.0
                };
                let label = format!(
                    "{}/{} files - {}",
                    progress.completed, progress.total, progress.current_file
                );
                progress_bar(ui, pct, &label);
            });
        }
    });
}

/// Get accent color for a mod loader
fn loader_accent_color(loader: &crate::core::instance::ModLoader) -> egui::Color32 {
    use crate::core::instance::ModLoader;
    match loader {
        ModLoader::Vanilla => TEXT_SECONDARY,
        ModLoader::Fabric => ACCENT_BLUE,
        ModLoader::Forge => ACCENT_ORANGE,
        ModLoader::NeoForge => ACCENT_RED,
        ModLoader::Quilt => ACCENT_PURPLE,
    }
}
