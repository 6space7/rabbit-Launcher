use crate::app::App;
use crate::ui::components::*;
use crate::ui::theme::*;

pub fn draw(ui: &mut egui::Ui, app: &mut App) {
    let instance_name = match &app.selected_instance {
        Some(name) => name.clone(),
        None => {
            app.current_view = crate::app::View::Instances;
            return;
        }
    };

    // Header
    ui.horizontal(|ui| {
        if ui.add(secondary_button("<  Back")).clicked() {
            app.current_view = crate::app::View::Instances;
            app.selected_instance = None;
        }
        ui.add_space(8.0);
        page_title(ui, &instance_name);
    });
    ui.add_space(SECTION_SPACING);

    // Tabs
    ui.horizontal(|ui| {
        let tabs = [
            (DetailTab::Overview, "Overview"),
            (DetailTab::Mods, "Mods"),
            (DetailTab::ResourcePacks, "Resource Packs"),
            (DetailTab::Worlds, "Worlds"),
            (DetailTab::Settings, "Settings"),
        ];
        for (tab, label) in &tabs {
            if tab_button(ui, label, app.detail_tab == *tab) {
                app.detail_tab = *tab;
            }
        }
    });

    // Tab underline separator
    ui.add_space(2.0);
    let (sep_rect, _) = ui.allocate_exact_size(
        egui::Vec2::new(ui.available_width(), 1.0),
        egui::Sense::hover(),
    );
    ui.painter()
        .rect_filled(sep_rect, egui::Rounding::ZERO, BORDER_SUBTLE);
    ui.add_space(SECTION_SPACING);

    let instance = match app.instances.get(&instance_name) {
        Some(i) => i.clone(),
        None => {
            ui.label(egui::RichText::new("Instance not found").color(ACCENT_RED));
            return;
        }
    };

    egui::ScrollArea::vertical().show(ui, |ui| match app.detail_tab {
        DetailTab::Overview => draw_overview(ui, app, &instance),
        DetailTab::Mods => draw_mods(ui, app, &instance),
        DetailTab::ResourcePacks => draw_resource_packs(ui, app, &instance),
        DetailTab::Worlds => draw_worlds(ui, app, &instance),
        DetailTab::Settings => draw_settings(ui, app, &instance_name),
    });
}

fn draw_overview(ui: &mut egui::Ui, app: &mut App, instance: &crate::core::instance::Instance) {
    // Instance info card
    card_frame(ui, |ui| {
        section_header(ui, "Instance Info");
        info_row(ui, "Name:", &instance.name);
        info_row(ui, "Minecraft:", &instance.minecraft_version);
        info_row(ui, "Mod Loader:", &format!("{}", instance.mod_loader));
        if let Some(ref v) = instance.mod_loader_version {
            info_row(ui, "Loader Version:", v);
        }
        info_row(
            ui,
            "Memory:",
            &format!("{} MB", instance.memory_mb.unwrap_or(2048)),
        );
        info_row(
            ui,
            "Created:",
            &instance.created_at.format("%Y-%m-%d %H:%M").to_string(),
        );
        if let Some(ref last) = instance.last_played {
            info_row(
                ui,
                "Last Played:",
                &last.format("%Y-%m-%d %H:%M").to_string(),
            );
        }
        let hours = instance.play_time_seconds / 3600;
        let minutes = (instance.play_time_seconds % 3600) / 60;
        info_row(ui, "Play Time:", &format!("{}h {}m", hours, minutes));
    });
    ui.add_space(CARD_SPACING);

    // Quick stats
    ui.horizontal(|ui| {
        stat_display(
            ui,
            "Mods",
            &format!("{}", instance.list_mods().len()),
            ACCENT_BLUE,
        );
        stat_display(
            ui,
            "Resource Packs",
            &format!("{}", instance.list_resource_packs().len()),
            ACCENT_PURPLE,
        );
        stat_display(
            ui,
            "Worlds",
            &format!("{}", instance.list_worlds().len()),
            ACCENT_ORANGE,
        );
    });
    ui.add_space(SECTION_SPACING);

    // Actions
    ui.horizontal(|ui| {
        if ui.add(primary_button("  Play  ")).clicked() {
            app.launch_instance(&instance.name);
        }
        ui.add_space(4.0);
        if ui.add(secondary_button("Open Folder")).clicked() {
            let _ = open::that(instance.game_dir());
        }
        ui.add_space(4.0);
        if ui.add(accent_button("Browse Mods")).clicked() {
            app.current_view = crate::app::View::ModsBrowser;
            app.selected_instance = Some(instance.name.clone());
        }
    });
}

fn draw_mods(ui: &mut egui::Ui, app: &mut App, instance: &crate::core::instance::Instance) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Installed Mods")
                .strong()
                .size(15.0)
                .color(TEXT_PRIMARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(accent_button("Browse Mods")).clicked() {
                app.current_view = crate::app::View::ModsBrowser;
            }
            ui.add_space(4.0);
            if ui.add(secondary_button("Open Folder")).clicked() {
                let _ = open::that(instance.mods_dir());
            }
        });
    });
    ui.add_space(CARD_SPACING);

    let mods = instance.list_mods();
    if mods.is_empty() {
        empty_state(
            ui,
            "~",
            "No mods installed",
            "Browse and install mods from the Mods tab",
        );
    } else {
        for mod_file in &mods {
            card_frame(ui, |ui| {
                ui.horizontal(|ui| {
                    let status_color = if mod_file.enabled {
                        ACCENT_GREEN
                    } else {
                        TEXT_MUTED
                    };
                    color_dot(ui, status_color);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(&mod_file.filename)
                                .size(13.0)
                                .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new(format_bytes(mod_file.size))
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(danger_button("Delete")).clicked() {
                            let _ = std::fs::remove_file(&mod_file.path);
                        }
                        ui.add_space(4.0);
                        let toggle_text = if mod_file.enabled {
                            "Disable"
                        } else {
                            "Enable"
                        };
                        if ui.add(secondary_button(toggle_text)).clicked() {
                            let new_path = if mod_file.enabled {
                                mod_file.path.with_extension("jar.disabled")
                            } else {
                                let name = mod_file
                                    .path
                                    .to_string_lossy()
                                    .trim_end_matches(".disabled")
                                    .to_string();
                                std::path::PathBuf::from(name)
                            };
                            let _ = std::fs::rename(&mod_file.path, &new_path);
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    }
}

fn draw_resource_packs(
    ui: &mut egui::Ui,
    _app: &mut App,
    instance: &crate::core::instance::Instance,
) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Resource Packs")
                .strong()
                .size(15.0)
                .color(TEXT_PRIMARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(secondary_button("Open Folder")).clicked() {
                let _ = open::that(instance.resourcepacks_dir());
            }
        });
    });
    ui.add_space(CARD_SPACING);

    let packs =
        crate::core::mods::resource_packs::list_resource_packs(&instance.resourcepacks_dir());
    if packs.is_empty() {
        empty_state(
            ui,
            "T",
            "No resource packs",
            "Drop .zip files into the resource packs folder",
        );
    } else {
        for pack in &packs {
            card_frame(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&pack.name)
                            .size(13.0)
                            .color(TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new(format_bytes(pack.size))
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(danger_button("Remove")).clicked() {
                            let _ = crate::core::mods::resource_packs::remove_resource_pack(
                                &instance.resourcepacks_dir(),
                                &pack.name,
                            );
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    }
}

fn draw_worlds(ui: &mut egui::Ui, app: &mut App, instance: &crate::core::instance::Instance) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("World Saves")
                .strong()
                .size(15.0)
                .color(TEXT_PRIMARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(secondary_button("Open Saves")).clicked() {
                let _ = open::that(instance.saves_dir());
            }
        });
    });
    ui.add_space(CARD_SPACING);

    let worlds = instance.list_worlds();
    if worlds.is_empty() {
        empty_state(ui, "W", "No worlds", "Play the game to create worlds!");
    } else {
        for world in &worlds {
            card_frame(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(&world.name)
                                .size(13.0)
                                .color(TEXT_PRIMARY)
                                .strong(),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format_bytes(world.size))
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                            );
                            if let Some(ref modified) = world.last_modified {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "| {}",
                                        modified.format("%Y-%m-%d")
                                    ))
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                                );
                            }
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(accent_button("Backup")).clicked() {
                            match crate::core::mods::worlds::backup_world(
                                &instance.saves_dir(),
                                &world.name,
                                &instance.name,
                            ) {
                                Ok(path) => {
                                    app.toasts
                                        .success(format!("Backup saved: {}", path.display()));
                                }
                                Err(e) => {
                                    app.toasts.error(format!("Backup failed: {}", e));
                                }
                            }
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    }

    // Backups section
    ui.add_space(SECTION_SPACING);
    section_header(ui, "Backups");

    let backups = crate::core::mods::worlds::list_backups();
    if backups.is_empty() {
        ui.label(
            egui::RichText::new("No backups yet")
                .size(12.0)
                .color(TEXT_MUTED),
        );
    } else {
        for backup in &backups {
            card_frame(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(&backup.name)
                                .size(13.0)
                                .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new(format_bytes(backup.size))
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(danger_button("Delete")).clicked() {
                            let _ = crate::core::mods::worlds::delete_backup(&backup.path);
                        }
                        ui.add_space(4.0);
                        if ui.add(accent_button("Restore")).clicked() {
                            match crate::core::mods::worlds::restore_world(
                                &instance.saves_dir(),
                                &backup.path,
                            ) {
                                Ok(name) => {
                                    app.toasts.success(format!("Restored world: {}", name));
                                }
                                Err(e) => {
                                    app.toasts.error(format!("Restore failed: {}", e));
                                }
                            }
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    }
}

fn draw_settings(ui: &mut egui::Ui, app: &mut App, instance_name: &str) {
    if let Some(instance) = app.instances.get_mut(instance_name) {
        card_frame(ui, |ui| {
            section_header(ui, "Instance Settings");

            // Memory
            ui.label(
                egui::RichText::new("Memory (RAM)")
                    .size(13.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(4.0);
            let mut mem = instance.memory_mb.unwrap_or(2048);
            if ui
                .add(
                    egui::Slider::new(&mut mem, 512..=16384)
                        .suffix(" MB")
                        .step_by(256.0),
                )
                .changed()
            {
                instance.memory_mb = Some(mem);
            }
            ui.add_space(12.0);

            // Resolution
            ui.label(
                egui::RichText::new("Window Resolution")
                    .size(13.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(4.0);
            let mut has_res = instance.resolution.is_some();
            ui.checkbox(&mut has_res, "Custom resolution");
            if has_res {
                let (mut w, mut h) = instance.resolution.unwrap_or((854, 480));
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("W:").size(12.0).color(TEXT_MUTED));
                    ui.add(egui::DragValue::new(&mut w).speed(1).range(320..=3840));
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("H:").size(12.0).color(TEXT_MUTED));
                    ui.add(egui::DragValue::new(&mut h).speed(1).range(240..=2160));
                });
                instance.resolution = Some((w, h));
            } else {
                instance.resolution = None;
            }
            ui.add_space(12.0);

            // Extra JVM args
            ui.label(
                egui::RichText::new("Extra JVM Arguments")
                    .size(13.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(4.0);
            let mut args_str = instance.extra_jvm_args.join(" ");
            if ui
                .add(
                    egui::TextEdit::multiline(&mut args_str)
                        .desired_rows(3)
                        .desired_width(ui.available_width())
                        .font(egui::TextStyle::Monospace),
                )
                .changed()
            {
                instance.extra_jvm_args = args_str.split_whitespace().map(String::from).collect();
            }
        });

        ui.add_space(SECTION_SPACING);
        if ui.add(primary_button("Save Settings")).clicked() {
            let _ = app.instances.save();
            app.toasts.success("Instance settings saved!");
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum DetailTab {
    #[default]
    Overview,
    Mods,
    ResourcePacks,
    Worlds,
    Settings,
}
