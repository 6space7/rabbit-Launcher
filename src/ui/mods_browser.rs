use crate::app::App;
use crate::core::mods::ModSource;
use crate::ui::components::*;
use crate::ui::theme::*;

pub fn draw(ui: &mut egui::Ui, app: &mut App) {
    // Header
    ui.horizontal(|ui| {
        page_title(ui, "Mod Browser");
        if let Some(ref name) = app.selected_instance {
            ui.add_space(8.0);
            status_badge(ui, &format!("for: {}", name), ACCENT_BLUE);
        }
    });
    ui.add_space(SECTION_SPACING);

    // Search bar row
    ui.horizontal(|ui| {
        let changed = search_bar(ui, &mut app.mod_search_query, "Search mods...");
        ui.add_space(4.0);

        // Source selector
        if tab_button(
            ui,
            "Modrinth",
            app.mod_search_source == ModSearchSource::Modrinth,
        ) {
            app.mod_search_source = ModSearchSource::Modrinth;
        }
        if tab_button(
            ui,
            "CurseForge",
            app.mod_search_source == ModSearchSource::CurseForge,
        ) {
            app.mod_search_source = ModSearchSource::CurseForge;
        }

        ui.add_space(8.0);

        // Content type
        if tab_button(ui, "Mods", app.mod_content_type == ModContentType::Mods) {
            app.mod_content_type = ModContentType::Mods;
        }
        if tab_button(
            ui,
            "Packs",
            app.mod_content_type == ModContentType::ResourcePacks,
        ) {
            app.mod_content_type = ModContentType::ResourcePacks;
        }

        ui.add_space(4.0);
        if ui.add(primary_button("Search")).clicked() || (changed && app.mod_search_query.len() > 2)
        {
            app.search_mods();
        }
    });
    ui.add_space(CARD_SPACING);

    // Results
    if app.searching_mods {
        loading_indicator(ui, "Searching...");
    } else if app.mod_search_results.is_empty() {
        if app.mod_search_query.is_empty() {
            empty_state(
                ui,
                "?",
                "Search for mods",
                "Type a search query and press Enter or click Search",
            );
        } else {
            empty_state(
                ui,
                "!",
                "No results found",
                "Try a different search query or source",
            );
        }
    } else {
        ui.label(
            egui::RichText::new(format!("{} results", app.mod_search_total))
                .size(12.0)
                .color(TEXT_MUTED),
        );
        ui.add_space(6.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            let mut to_show_versions: Option<usize> = None;

            for (idx, result) in app.mod_search_results.iter().enumerate() {
                card_frame(ui, |ui| {
                    ui.horizontal(|ui| {
                        // Icon
                        let icon_color = match result.source {
                            ModSource::Modrinth => ACCENT_GREEN,
                            ModSource::CurseForge => ACCENT_ORANGE,
                        };
                        let icon_char = result
                            .name
                            .chars()
                            .next()
                            .unwrap_or('?')
                            .to_uppercase()
                            .to_string();
                        icon_square(ui, 40.0, &icon_char, icon_color, icon_color);
                        ui.add_space(6.0);

                        // Mod info
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(&result.name)
                                        .size(14.0)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(format!("by {}", result.author))
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                            });
                            ui.label(
                                egui::RichText::new(&result.description)
                                    .size(12.0)
                                    .color(TEXT_SECONDARY),
                            );
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} downloads",
                                        format_downloads(result.downloads)
                                    ))
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                                );
                                ui.label(
                                    egui::RichText::new(format!("| {}", result.source))
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                                if !result.categories.is_empty() {
                                    let cats = result
                                        .categories
                                        .iter()
                                        .take(3)
                                        .cloned()
                                        .collect::<Vec<_>>()
                                        .join(", ");
                                    ui.label(
                                        egui::RichText::new(format!("| {}", cats))
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                    );
                                }
                            });
                        });

                        // Install button
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(primary_button("Install")).clicked() {
                                to_show_versions = Some(idx);
                            }
                        });
                    });
                });
                ui.add_space(CARD_SPACING);
            }

            if let Some(idx) = to_show_versions {
                let result = &app.mod_search_results[idx];
                app.selected_mod_id = Some(result.id.clone());
                app.selected_mod_source = Some(result.source.clone());
                app.fetch_mod_versions();
            }
        });
    }

    // Mod version selection window
    if app.selected_mod_id.is_some() {
        draw_version_picker(ui, app);
    }
}

fn draw_version_picker(ui: &mut egui::Ui, app: &mut App) {
    egui::Window::new("Select Version")
        .collapsible(false)
        .resizable(true)
        .default_size([520.0, 400.0])
        .frame(
            egui::Frame::none()
                .fill(BG_SURFACE)
                .rounding(egui::Rounding::same(12.0))
                .stroke(egui::Stroke::new(1.0, BORDER_DEFAULT))
                .inner_margin(egui::Margin::same(16.0)),
        )
        .show(ui.ctx(), |ui| {
            if app.loading_mod_versions {
                loading_indicator(ui, "Loading versions...");
            } else if app.mod_versions.is_empty() {
                ui.label(egui::RichText::new("No compatible versions found").color(TEXT_SECONDARY));
            } else {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let versions: Vec<_> = app.mod_versions.clone();
                    for version in &versions {
                        card_frame(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&version.name)
                                            .size(13.0)
                                            .strong()
                                            .color(TEXT_PRIMARY),
                                    );
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(&version.version_number)
                                                .size(12.0)
                                                .color(TEXT_SECONDARY),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "| {}",
                                                format_bytes(version.size)
                                            ))
                                            .size(12.0)
                                            .color(TEXT_MUTED),
                                        );
                                    });
                                    if !version.mc_versions.is_empty() {
                                        let vers = version
                                            .mc_versions
                                            .iter()
                                            .take(5)
                                            .cloned()
                                            .collect::<Vec<_>>()
                                            .join(", ");
                                        ui.label(
                                            egui::RichText::new(format!("MC: {}", vers))
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    }
                                    if !version.loaders.is_empty() {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Loaders: {}",
                                                version.loaders.join(", ")
                                            ))
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                        );
                                    }
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.add(primary_button("Download")).clicked() {
                                            app.install_mod_version(version.clone());
                                        }
                                    },
                                );
                            });
                        });
                        ui.add_space(4.0);
                    }
                });
            }

            ui.add_space(CARD_SPACING);
            if ui.add(secondary_button("Close")).clicked() {
                app.selected_mod_id = None;
                app.mod_versions.clear();
            }
        });
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum ModSearchSource {
    #[default]
    Modrinth,
    CurseForge,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum ModContentType {
    #[default]
    Mods,
    ResourcePacks,
}
