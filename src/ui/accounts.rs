use crate::app::App;
use crate::ui::components::*;
use crate::ui::theme::*;

pub fn draw(ui: &mut egui::Ui, app: &mut App) {
    page_title(ui, "Accounts");
    ui.add_space(SECTION_SPACING);

    // Add account buttons
    ui.horizontal(|ui| {
        if ui.add(primary_button("  + Microsoft Account  ")).clicked() {
            app.start_microsoft_auth();
        }
        ui.add_space(4.0);
        if ui.add(secondary_button("  + Offline Account  ")).clicked() {
            app.show_offline_dialog = true;
        }
    });
    ui.add_space(SECTION_SPACING);

    // Microsoft auth status
    if let Some(ref device_code) = app.ms_device_code {
        let verification_uri = device_code.verification_uri.clone();
        let user_code = device_code.user_code.clone();

        elevated_card(ui, |ui| {
            ui.label(
                egui::RichText::new("Microsoft Login")
                    .size(15.0)
                    .strong()
                    .color(ACCENT_BLUE),
            );
            ui.add_space(8.0);

            ui.label(
                egui::RichText::new("1. Open your browser and go to:")
                    .size(13.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(&verification_uri)
                    .strong()
                    .color(ACCENT_BLUE)
                    .size(15.0),
            );
            ui.add_space(8.0);

            ui.label(
                egui::RichText::new("2. Enter this code:")
                    .size(13.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(&user_code)
                    .strong()
                    .color(ACCENT_GREEN)
                    .size(22.0),
            );
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                if ui.add(accent_button("Open Browser")).clicked() {
                    let _ = open::that(&verification_uri);
                }
                ui.add_space(8.0);
                ui.spinner();
                ui.label(
                    egui::RichText::new("Waiting for authentication...")
                        .size(12.0)
                        .color(TEXT_MUTED),
                );
            });
            ui.add_space(6.0);
            if ui.add(secondary_button("Cancel")).clicked() {
                app.ms_device_code = None;
            }
        });
        ui.add_space(SECTION_SPACING);
    }

    // Offline account dialog
    if app.show_offline_dialog {
        card_frame(ui, |ui| {
            ui.label(
                egui::RichText::new("Add Offline Account")
                    .size(15.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(8.0);

            ui.label(
                egui::RichText::new("Username")
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut app.offline_username)
                    .hint_text(egui::RichText::new("Player name").color(TEXT_MUTED))
                    .desired_width(300.0)
                    .margin(egui::Margin::symmetric(10.0, 8.0)),
            );
            ui.add_space(8.0);

            let valid = !app.offline_username.is_empty()
                && app.offline_username.len() <= 16
                && app
                    .offline_username
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '_');

            ui.horizontal(|ui| {
                ui.add_enabled_ui(valid, |ui| {
                    if ui.add(primary_button("Add Account")).clicked() && valid {
                        app.add_offline_account();
                    }
                });
                ui.add_space(4.0);
                if ui.add(secondary_button("Cancel")).clicked() {
                    app.show_offline_dialog = false;
                    app.offline_username.clear();
                }
            });

            if !app.offline_username.is_empty() && app.offline_username.len() > 16 {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Username must be 16 characters or less")
                        .size(12.0)
                        .color(ACCENT_RED),
                );
            }
        });
        ui.add_space(SECTION_SPACING);
    }

    // Account list
    section_header(ui, "Your Accounts");

    if app.account_store.accounts.is_empty() {
        empty_state(
            ui,
            "@",
            "No accounts",
            "Add a Microsoft or offline account to get started",
        );
    } else {
        let active_uuid = app.account_store.active_uuid.clone();
        let mut to_activate: Option<String> = None;
        let mut to_remove: Option<String> = None;

        for account in &app.account_store.accounts {
            let is_active = active_uuid.as_deref() == Some(&account.uuid);

            card_frame(ui, |ui| {
                ui.horizontal(|ui| {
                    // Avatar
                    let color = if account.is_microsoft {
                        ACCENT_BLUE
                    } else {
                        TEXT_SECONDARY
                    };
                    icon_circle(
                        ui,
                        38.0,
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
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(&account.username)
                                    .size(15.0)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            if is_active {
                                status_badge(ui, "Active", ACCENT_GREEN);
                            }
                        });
                        let account_type = if account.is_microsoft {
                            "Microsoft"
                        } else {
                            "Offline"
                        };
                        ui.label(
                            egui::RichText::new(format!(
                                "{}  |  {}...",
                                account_type,
                                &account.uuid[..8.min(account.uuid.len())]
                            ))
                            .size(12.0)
                            .color(TEXT_MUTED),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(danger_button("Remove")).clicked() {
                            to_remove = Some(account.uuid.clone());
                        }
                        if !is_active {
                            ui.add_space(4.0);
                            if ui.add(accent_button("Set Active")).clicked() {
                                to_activate = Some(account.uuid.clone());
                            }
                        }
                    });
                });
            });
            ui.add_space(CARD_SPACING);
        }

        if let Some(uuid) = to_activate {
            app.account_store.set_active(&uuid);
            let _ = app.account_store.save();
            app.active_account = app.account_store.active_account().cloned();
        }
        if let Some(uuid) = to_remove {
            app.account_store.remove_account(&uuid);
            let _ = app.account_store.save();
            app.active_account = app.account_store.active_account().cloned();
        }
    }
}
