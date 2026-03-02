use crate::app::App;
use crate::core::instance::ModLoader;
use crate::ui::components::*;
use crate::ui::theme::*;

pub fn draw(ui: &mut egui::Ui, app: &mut App) {
    // Header with back button
    ui.horizontal(|ui| {
        if ui.add(secondary_button("<  Back")).clicked() {
            app.current_view = crate::app::View::Instances;
            app.create_instance_state = Default::default();
        }
        ui.add_space(8.0);
        page_title(ui, "Create Instance");
    });
    ui.add_space(SECTION_SPACING);

    egui::ScrollArea::vertical().show(ui, |ui| {
        // ── Instance Name ──────────────────────────────────────
        card_frame(ui, |ui| {
            ui.label(
                egui::RichText::new("Instance Name")
                    .size(14.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::singleline(&mut app.create_instance_state.name)
                    .hint_text(egui::RichText::new("My Minecraft Instance").color(TEXT_MUTED))
                    .desired_width(420.0)
                    .margin(egui::Margin::symmetric(10.0, 8.0)),
            );
        });
        ui.add_space(CARD_SPACING);

        // ── Minecraft Version ──────────────────────────────────
        card_frame(ui, |ui| {
            ui.label(
                egui::RichText::new("Minecraft Version")
                    .size(14.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0);

            // Version filter tabs
            ui.horizontal(|ui| {
                if tab_button(
                    ui,
                    "Releases",
                    app.create_instance_state.version_filter == VersionFilter::Releases,
                ) {
                    app.create_instance_state.version_filter = VersionFilter::Releases;
                }
                if tab_button(
                    ui,
                    "Snapshots",
                    app.create_instance_state.version_filter == VersionFilter::Snapshots,
                ) {
                    app.create_instance_state.version_filter = VersionFilter::Snapshots;
                }
                if tab_button(
                    ui,
                    "All",
                    app.create_instance_state.version_filter == VersionFilter::All,
                ) {
                    app.create_instance_state.version_filter = VersionFilter::All;
                }
            });
            ui.add_space(6.0);

            // Version search
            ui.add(
                egui::TextEdit::singleline(&mut app.create_instance_state.version_search)
                    .hint_text(egui::RichText::new("Filter versions...").color(TEXT_MUTED))
                    .desired_width(300.0)
                    .margin(egui::Margin::symmetric(10.0, 8.0)),
            );
            ui.add_space(6.0);

            if let Some(ref manifest) = app.version_manifest {
                let version_filter = app.create_instance_state.version_filter.clone();
                let version_search = app.create_instance_state.version_search.clone();
                let versions: Vec<_> = manifest
                    .versions
                    .iter()
                    .filter(|v| match version_filter {
                        VersionFilter::Releases => v.version_type == "release",
                        VersionFilter::Snapshots => v.version_type == "snapshot",
                        VersionFilter::All => true,
                    })
                    .filter(|v| version_search.is_empty() || v.id.contains(&version_search))
                    .take(50)
                    .collect();

                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        for ver in &versions {
                            let selected = app.create_instance_state.minecraft_version == ver.id;
                            let text_color = if selected { ACCENT_GREEN } else { TEXT_PRIMARY };
                            let bg = if selected {
                                ACCENT_GREEN.linear_multiply(0.08)
                            } else {
                                egui::Color32::TRANSPARENT
                            };

                            let resp = ui.add(
                                egui::Button::new(
                                    egui::RichText::new(format!(
                                        "  {}  ({})",
                                        ver.id, ver.version_type
                                    ))
                                    .color(text_color)
                                    .size(13.0),
                                )
                                .fill(bg)
                                .stroke(if selected {
                                    egui::Stroke::new(1.0, ACCENT_GREEN.linear_multiply(0.3))
                                } else {
                                    egui::Stroke::NONE
                                })
                                .min_size(egui::Vec2::new(ui.available_width(), 30.0))
                                .rounding(egui::Rounding::same(6.0)),
                            );
                            if resp.clicked() {
                                app.create_instance_state.minecraft_version = ver.id.clone();
                            }
                        }
                    });
            } else {
                loading_indicator(ui, "Loading versions...");
            }

            if !app.create_instance_state.minecraft_version.is_empty() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    color_dot(ui, ACCENT_GREEN);
                    ui.label(
                        egui::RichText::new(format!(
                            "Selected: {}",
                            app.create_instance_state.minecraft_version
                        ))
                        .color(ACCENT_GREEN)
                        .strong()
                        .size(13.0),
                    );
                });
            }
        });
        ui.add_space(CARD_SPACING);

        // ── Mod Loader ─────────────────────────────────────────
        card_frame(ui, |ui| {
            ui.label(
                egui::RichText::new("Mod Loader")
                    .size(14.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                let loaders = [
                    (ModLoader::Vanilla, "Vanilla", TEXT_SECONDARY),
                    (ModLoader::Fabric, "Fabric", ACCENT_BLUE),
                    (ModLoader::Quilt, "Quilt", ACCENT_PURPLE),
                    (ModLoader::Forge, "Forge", ACCENT_ORANGE),
                    (ModLoader::NeoForge, "NeoForge", ACCENT_RED),
                ];

                for (loader, name, color) in &loaders {
                    let selected = app.create_instance_state.mod_loader == *loader;
                    let fill = if selected {
                        color.linear_multiply(0.15)
                    } else {
                        BG_INPUT
                    };
                    let stroke = if selected {
                        egui::Stroke::new(1.5, *color)
                    } else {
                        egui::Stroke::new(1.0, BORDER_SUBTLE)
                    };

                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(*name)
                                    .color(if selected { *color } else { TEXT_SECONDARY })
                                    .size(13.0),
                            )
                            .fill(fill)
                            .stroke(stroke)
                            .rounding(egui::Rounding::same(BUTTON_ROUNDING))
                            .min_size(egui::Vec2::new(80.0, 34.0)),
                        )
                        .clicked()
                    {
                        app.create_instance_state.mod_loader = loader.clone();
                        app.create_instance_state.loader_version = String::new();
                    }
                }
            });

            // Loader version
            if app.create_instance_state.mod_loader != ModLoader::Vanilla
                && !app.create_instance_state.minecraft_version.is_empty()
            {
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("Loader Version")
                        .size(13.0)
                        .color(TEXT_SECONDARY),
                );
                ui.add_space(4.0);

                if app.loader_versions.is_empty() && !app.loading_loader_versions {
                    if ui.add(accent_button("Fetch Versions")).clicked() {
                        let mod_loader = app.create_instance_state.mod_loader.clone();
                        let mc_version = app.create_instance_state.minecraft_version.clone();
                        app.fetch_loader_versions(&mod_loader, &mc_version);
                    }
                } else if app.loading_loader_versions {
                    loading_indicator(ui, "Loading loader versions...");
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(150.0)
                        .show(ui, |ui| {
                            for lv in &app.loader_versions {
                                let selected =
                                    app.create_instance_state.loader_version == lv.version;
                                let text = if lv.stable {
                                    format!("{}  (stable)", lv.version)
                                } else {
                                    lv.version.clone()
                                };
                                let color = if selected { ACCENT_GREEN } else { TEXT_PRIMARY };
                                let bg = if selected {
                                    ACCENT_GREEN.linear_multiply(0.08)
                                } else {
                                    egui::Color32::TRANSPARENT
                                };

                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(&text).color(color).size(13.0),
                                        )
                                        .fill(bg)
                                        .stroke(if selected {
                                            egui::Stroke::new(
                                                1.0,
                                                ACCENT_GREEN.linear_multiply(0.3),
                                            )
                                        } else {
                                            egui::Stroke::NONE
                                        })
                                        .min_size(egui::Vec2::new(ui.available_width(), 28.0))
                                        .rounding(egui::Rounding::same(6.0)),
                                    )
                                    .clicked()
                                {
                                    app.create_instance_state.loader_version = lv.version.clone();
                                }
                            }
                        });
                }
            }
        });
        ui.add_space(CARD_SPACING);

        // ── Memory ─────────────────────────────────────────────
        card_frame(ui, |ui| {
            ui.label(
                egui::RichText::new("Memory (RAM)")
                    .size(14.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Slider::new(&mut app.create_instance_state.memory_mb, 512..=16384)
                        .suffix(" MB")
                        .step_by(256.0),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "({:.1} GB)",
                        app.create_instance_state.memory_mb as f64 / 1024.0
                    ))
                    .color(TEXT_SECONDARY)
                    .size(12.0),
                );
            });
        });
        ui.add_space(SECTION_SPACING);

        // ── Create Button ──────────────────────────────────────
        let can_create = !app.create_instance_state.name.is_empty()
            && !app.create_instance_state.minecraft_version.is_empty()
            && (app.create_instance_state.mod_loader == ModLoader::Vanilla
                || !app.create_instance_state.loader_version.is_empty());

        ui.vertical_centered(|ui| {
            ui.add_enabled_ui(can_create, |ui| {
                if ui.add(primary_button("  Create Instance  ")).clicked() && can_create {
                    app.create_instance();
                }
            });

            if !can_create {
                ui.add_space(6.0);
                let mut missing = Vec::new();
                if app.create_instance_state.name.is_empty() {
                    missing.push("name");
                }
                if app.create_instance_state.minecraft_version.is_empty() {
                    missing.push("MC version");
                }
                if app.create_instance_state.mod_loader != ModLoader::Vanilla
                    && app.create_instance_state.loader_version.is_empty()
                {
                    missing.push("loader version");
                }
                ui.label(
                    egui::RichText::new(format!("Missing: {}", missing.join(", ")))
                        .size(12.0)
                        .color(ACCENT_RED),
                );
            }
        });
    });
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum VersionFilter {
    #[default]
    Releases,
    Snapshots,
    All,
}

#[derive(Debug, Clone)]
pub struct CreateInstanceState {
    pub name: String,
    pub minecraft_version: String,
    pub mod_loader: ModLoader,
    pub loader_version: String,
    pub memory_mb: u32,
    pub version_search: String,
    pub version_filter: VersionFilter,
}

impl Default for CreateInstanceState {
    fn default() -> Self {
        Self {
            name: String::new(),
            minecraft_version: String::new(),
            mod_loader: ModLoader::Vanilla,
            loader_version: String::new(),
            memory_mb: 2048,
            version_search: String::new(),
            version_filter: VersionFilter::Releases,
        }
    }
}
