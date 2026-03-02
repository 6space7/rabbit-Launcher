use crate::ui::theme::*;
use egui::{Color32, FontFamily, FontId, Rounding, Stroke, Vec2};

// ── Card Components ────────────────────────────────────────────────────────

/// A styled card container with subtle border
pub fn card_frame(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(BG_SURFACE)
        .rounding(Rounding::same(CARD_ROUNDING))
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width() - 2.0);
            add_contents(ui);
        });
}

/// A hoverable card that responds to clicks
pub fn hoverable_card(
    ui: &mut egui::Ui,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let frame = egui::Frame::none()
        .fill(BG_SURFACE)
        .rounding(Rounding::same(CARD_ROUNDING))
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .inner_margin(egui::Margin::same(14.0));

    let response = frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width() - 2.0);
        add_contents(ui);
    });

    let resp = response.response.interact(egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(
            resp.rect,
            Rounding::same(CARD_ROUNDING),
            Color32::from_rgba_unmultiplied(255, 255, 255, 4),
        );
        ui.painter().rect_stroke(
            resp.rect,
            Rounding::same(CARD_ROUNDING),
            Stroke::new(1.0, ACCENT_GREEN.linear_multiply(0.3)),
        );
    }
    resp
}

/// Elevated card for important content
pub fn elevated_card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(BG_ELEVATED)
        .rounding(Rounding::same(CARD_ROUNDING))
        .stroke(Stroke::new(1.0, BORDER_DEFAULT))
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width() - 2.0);
            add_contents(ui);
        });
}

// ── Badge / Tag Components ─────────────────────────────────────────────────

/// Status badge with color
pub fn status_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        FontId::new(10.0, FontFamily::Proportional),
        color,
    );
    let text_size = galley.size();
    let padding = Vec2::new(10.0, 4.0);
    let total_size = text_size + padding * 2.0;

    let (rect, _) = ui.allocate_exact_size(total_size, egui::Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, Rounding::same(12.0), color.linear_multiply(0.12));
    painter.rect_stroke(
        rect,
        Rounding::same(12.0),
        Stroke::new(0.5, color.linear_multiply(0.3)),
    );
    painter.galley(
        rect.center() - text_size / 2.0,
        galley,
        Color32::TRANSPARENT,
    );
}

/// Colored dot indicator
pub fn color_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
}

// ── Navigation ─────────────────────────────────────────────────────────────

/// Sidebar navigation button
pub fn nav_button(ui: &mut egui::Ui, label: &str, icon: &str, active: bool) -> bool {
    let fill = if active {
        ACCENT_GREEN.linear_multiply(0.12)
    } else {
        Color32::TRANSPARENT
    };
    let text_color = if active { ACCENT_GREEN } else { TEXT_SECONDARY };

    let button = egui::Button::new(
        egui::RichText::new(format!("  {}  {}", icon, label))
            .color(text_color)
            .size(13.0),
    )
    .fill(fill)
    .stroke(if active {
        Stroke::new(1.0, ACCENT_GREEN.linear_multiply(0.3))
    } else {
        Stroke::NONE
    })
    .rounding(Rounding::same(8.0))
    .min_size(Vec2::new(SIDEBAR_WIDTH - 32.0, 34.0));

    let response = ui.add(button);

    // Active indicator bar on left
    if active {
        let indicator = egui::Rect::from_min_size(
            response.rect.left_top(),
            Vec2::new(3.0, response.rect.height()),
        );
        ui.painter().rect_filled(
            indicator,
            Rounding {
                nw: 0.0,
                sw: 0.0,
                ne: 2.0,
                se: 2.0,
            },
            ACCENT_GREEN,
        );
    }

    response.clicked()
}

// ── Loading / Empty States ─────────────────────────────────────────────────

/// Loading spinner text
pub fn loading_indicator(ui: &mut egui::Ui, message: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(24.0);
        ui.spinner();
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(message)
                .color(TEXT_SECONDARY)
                .size(13.0),
        );
    });
}

/// Empty state message
pub fn empty_state(ui: &mut egui::Ui, icon: &str, title: &str, description: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(40.0);

        // Icon in a circle
        let (rect, _) = ui.allocate_exact_size(Vec2::new(56.0, 56.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(rect, Rounding::same(28.0), BG_ELEVATED);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            icon,
            FontId::new(22.0, FontFamily::Monospace),
            TEXT_MUTED,
        );

        ui.add_space(16.0);
        ui.label(
            egui::RichText::new(title)
                .size(17.0)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(description)
                .size(13.0)
                .color(TEXT_SECONDARY),
        );
        ui.add_space(8.0);
    });
}

// ── Data Display ───────────────────────────────────────────────────────────

/// Info row (label: value) with better spacing
pub fn info_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).color(TEXT_MUTED).size(13.0));
        ui.label(egui::RichText::new(value).color(TEXT_PRIMARY).size(13.0));
    });
}

/// Stat card - displays a label and a large number
pub fn stat_display(ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
    egui::Frame::none()
        .fill(BG_SURFACE)
        .rounding(Rounding::same(CARD_ROUNDING))
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_width(130.0);
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(label).size(11.0).color(TEXT_MUTED));
                ui.add_space(4.0);
                ui.label(egui::RichText::new(value).size(26.0).strong().color(color));
            });
        });
}

// ── Input Components ───────────────────────────────────────────────────────

/// Search bar with placeholder
pub fn search_bar(ui: &mut egui::Ui, query: &mut String, placeholder: &str) -> bool {
    let response = ui.add(
        egui::TextEdit::singleline(query)
            .hint_text(egui::RichText::new(placeholder).color(TEXT_MUTED))
            .desired_width(ui.available_width().min(380.0))
            .margin(egui::Margin::symmetric(10.0, 8.0))
            .font(egui::TextStyle::Body),
    );
    response.changed()
}

// ── Tab Bar ────────────────────────────────────────────────────────────────

/// Horizontal tab button
pub fn tab_button(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let color = if active { ACCENT_GREEN } else { TEXT_SECONDARY };
    let fill = if active {
        ACCENT_GREEN.linear_multiply(0.1)
    } else {
        Color32::TRANSPARENT
    };

    let resp = ui.add(
        egui::Button::new(egui::RichText::new(label).color(color).size(13.0))
            .fill(fill)
            .stroke(if active {
                Stroke::new(1.0, ACCENT_GREEN.linear_multiply(0.3))
            } else {
                Stroke::NONE
            })
            .rounding(Rounding::same(6.0))
            .min_size(Vec2::new(0.0, 30.0)),
    );

    resp.clicked()
}

// ── Icon Helpers ───────────────────────────────────────────────────────────

/// Draw a circular icon with a character
pub fn icon_circle(
    ui: &mut egui::Ui,
    size: f32,
    letter: &str,
    bg_color: Color32,
    text_color: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size, size), egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        Rounding::same(size / 2.0),
        bg_color.linear_multiply(0.15),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter,
        FontId::new(size * 0.45, FontFamily::Proportional),
        text_color,
    );
}

/// Draw a square icon with rounded corners
pub fn icon_square(
    ui: &mut egui::Ui,
    size: f32,
    letter: &str,
    bg_color: Color32,
    text_color: Color32,
) -> egui::Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size, size), egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        Rounding::same(size * 0.2),
        bg_color.linear_multiply(0.15),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter,
        FontId::new(size * 0.4, FontFamily::Proportional),
        text_color,
    );
    rect
}
