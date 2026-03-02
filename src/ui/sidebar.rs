use crate::app::{App, View};
use crate::ui::components::nav_button;
use crate::ui::theme::*;

/// Draw the sidebar navigation panel
pub fn draw_sidebar(ctx: &egui::Context, app: &mut App) {
    egui::SidePanel::left("sidebar")
        .exact_width(SIDEBAR_WIDTH)
        .frame(
            egui::Frame::none()
                .fill(BG_SIDEBAR)
                .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
                .inner_margin(egui::Margin::same(16.0)),
        )
        .show(ctx, |ui| {
            ui.add_space(4.0);

            // App branding
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("Minecraft Rabbit")
                        .size(17.0)
                        .strong()
                        .color(ACCENT_GREEN),
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .size(10.0)
                        .color(TEXT_MUTED),
                );
            });

            ui.add_space(16.0);

            // Separator with subtle styling
            let sep_rect = ui.allocate_space(egui::Vec2::new(ui.available_width(), 1.0));
            ui.painter()
                .rect_filled(sep_rect.1, egui::Rounding::ZERO, BORDER_SUBTLE);

            ui.add_space(12.0);

            // Label
            ui.label(
                egui::RichText::new("NAVIGATION")
                    .size(10.0)
                    .color(TEXT_MUTED)
                    .strong(),
            );
            ui.add_space(6.0);

            // Navigation items
            let nav_items = [
                (View::Home, "Home", "H"),
                (View::Instances, "Instances", "#"),
                (View::ModsBrowser, "Mod Browser", "~"),
                (View::Accounts, "Accounts", "@"),
                (View::Settings, "Settings", "*"),
            ];

            for (view, label, icon) in &nav_items {
                let active = app.current_view == *view;
                if nav_button(ui, label, icon, active) {
                    app.current_view = view.clone();
                }
                ui.add_space(2.0);
            }

            ui.add_space(16.0);

            // Separator
            let sep_rect = ui.allocate_space(egui::Vec2::new(ui.available_width(), 1.0));
            ui.painter()
                .rect_filled(sep_rect.1, egui::Rounding::ZERO, BORDER_SUBTLE);

            ui.add_space(12.0);

            // Active account section
            ui.label(
                egui::RichText::new("ACCOUNT")
                    .size(10.0)
                    .color(TEXT_MUTED)
                    .strong(),
            );
            ui.add_space(6.0);

            if let Some(ref account) = app.active_account {
                // Account card in sidebar
                egui::Frame::none()
                    .fill(BG_ELEVATED)
                    .rounding(egui::Rounding::same(8.0))
                    .inner_margin(egui::Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // Avatar circle
                            let avatar_color = if account.is_microsoft {
                                ACCENT_BLUE
                            } else {
                                TEXT_SECONDARY
                            };
                            let (rect, _) = ui.allocate_exact_size(
                                egui::Vec2::new(28.0, 28.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                rect,
                                egui::Rounding::same(14.0),
                                avatar_color.linear_multiply(0.2),
                            );
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                &account
                                    .username
                                    .chars()
                                    .next()
                                    .unwrap_or('?')
                                    .to_uppercase()
                                    .to_string(),
                                egui::FontId::new(12.0, egui::FontFamily::Proportional),
                                avatar_color,
                            );

                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(&account.username)
                                        .size(12.0)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                let kind = if account.is_microsoft {
                                    "Microsoft"
                                } else {
                                    "Offline"
                                };
                                ui.label(egui::RichText::new(kind).size(10.0).color(TEXT_MUTED));
                            });
                        });
                    });
            } else {
                egui::Frame::none()
                    .fill(BG_ELEVATED)
                    .rounding(egui::Rounding::same(8.0))
                    .inner_margin(egui::Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("No account")
                                .size(12.0)
                                .color(TEXT_MUTED),
                        );
                        ui.add_space(4.0);
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("Add Account")
                                        .size(11.0)
                                        .color(ACCENT_GREEN),
                                )
                                .fill(ACCENT_GREEN.linear_multiply(0.1))
                                .rounding(egui::Rounding::same(4.0)),
                            )
                            .clicked()
                        {
                            app.current_view = View::Accounts;
                        }
                    });
            }

            // Bottom section with status/progress
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.add_space(4.0);

                // Download progress bar
                if let Some(ref progress) = app.download_progress {
                    let pct = if progress.total > 0 {
                        progress.completed as f32 / progress.total as f32
                    } else {
                        0.0
                    };
                    let bar_text = format!("{:.0}%", pct * 100.0);
                    crate::ui::theme::progress_bar(ui, pct, &bar_text);
                    ui.add_space(4.0);
                }

                // Java install status
                if app.installing_java {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        let status = app
                            .java_install_status
                            .as_deref()
                            .unwrap_or("Installing...");
                        ui.label(egui::RichText::new(status).size(10.0).color(ACCENT_ORANGE));
                    });
                }
            });
        });
}
