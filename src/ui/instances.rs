use crate::app::App;
use crate::core::instance::ModLoader;
use crate::ui::components::*;
use crate::ui::theme::*;

pub fn draw(ui: &mut egui::Ui, app: &mut App) {
    // Header row
    ui.horizontal(|ui| {
        page_title(ui, "Instances");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(primary_button("  + New Instance  ")).clicked() {
                app.current_view = crate::app::View::CreateInstance;
            }
        });
    });
    ui.add_space(SECTION_SPACING);

    // Search / filter bar
    ui.horizontal(|ui| {
        search_bar(ui, &mut app.instance_search, "Search instances...");
    });
    ui.add_space(CARD_SPACING);

    if app.instances.instances.is_empty() {
        empty_state(
            ui,
            "[ ]",
            "No instances",
            "Click '+ New Instance' to create your first one",
        );
        return;
    }

    let search = app.instance_search.to_lowercase();
    let filtered: Vec<_> = app
        .instances
        .instances
        .iter()
        .filter(|i| {
            search.is_empty()
                || i.name.to_lowercase().contains(&search)
                || i.minecraft_version.contains(&search)
        })
        .collect();

    let mut to_launch: Option<String> = None;
    let mut to_delete: Option<String> = None;
    let mut to_detail: Option<String> = None;

    egui::ScrollArea::vertical().show(ui, |ui| {
        for instance in &filtered {
            let resp = hoverable_card(ui, |ui| {
                ui.horizontal(|ui| {
                    // Instance icon
                    let icon_char = instance
                        .name
                        .chars()
                        .next()
                        .unwrap_or('?')
                        .to_uppercase()
                        .to_string();
                    let loader_color = loader_accent_color(&instance.mod_loader);

                    icon_square(ui, 46.0, &icon_char, loader_color, loader_color);
                    ui.add_space(6.0);

                    // Instance info
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(&instance.name)
                                .size(15.0)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Minecraft {}",
                                    instance.minecraft_version
                                ))
                                .size(12.0)
                                .color(TEXT_SECONDARY),
                            );
                            color_dot(ui, loader_color);
                            ui.label(
                                egui::RichText::new(format!("{}", instance.mod_loader))
                                    .size(12.0)
                                    .color(loader_color),
                            );
                            if let Some(ref lv) = instance.mod_loader_version {
                                ui.label(egui::RichText::new(lv).size(11.0).color(TEXT_MUTED));
                            }
                        });
                        ui.horizontal(|ui| {
                            let mem = instance.memory_mb.unwrap_or(2048);
                            ui.label(
                                egui::RichText::new(format!("{}MB RAM", mem))
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                            );
                            if instance.play_time_seconds > 0 {
                                let hours = instance.play_time_seconds / 3600;
                                let minutes = (instance.play_time_seconds % 3600) / 60;
                                ui.label(
                                    egui::RichText::new(format!(
                                        "| {}h {}m played",
                                        hours, minutes
                                    ))
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                                );
                            }
                        });
                    });

                    // Action buttons
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(danger_button("Delete")).clicked() {
                            to_delete = Some(instance.name.clone());
                        }
                        ui.add_space(4.0);
                        if ui.add(secondary_button("Details")).clicked() {
                            to_detail = Some(instance.name.clone());
                        }
                        ui.add_space(4.0);
                        if ui.add(primary_button("  Play  ")).clicked() {
                            to_launch = Some(instance.name.clone());
                        }
                    });
                });
            });

            if resp.clicked() {
                to_detail = Some(instance.name.clone());
            }
            ui.add_space(CARD_SPACING);
        }
    });

    // Handle actions
    if let Some(name) = to_launch {
        app.launch_instance(&name);
    }
    if let Some(name) = to_delete {
        app.delete_instance(&name);
    }
    if let Some(name) = to_detail {
        app.selected_instance = Some(name);
        app.current_view = crate::app::View::InstanceDetail;
    }
}

fn loader_accent_color(loader: &ModLoader) -> egui::Color32 {
    match loader {
        ModLoader::Vanilla => TEXT_SECONDARY,
        ModLoader::Fabric => ACCENT_BLUE,
        ModLoader::Forge => ACCENT_ORANGE,
        ModLoader::NeoForge => ACCENT_RED,
        ModLoader::Quilt => ACCENT_PURPLE,
    }
}
