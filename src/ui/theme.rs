use egui::{Color32, FontFamily, FontId, Rounding, Stroke, Style, TextStyle, Vec2, Visuals};

// ── Background Layers ──────────────────────────────────────────────────────
pub const BG_BASE: Color32 = Color32::from_rgb(15, 17, 23);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(20, 22, 30);
pub const BG_SURFACE: Color32 = Color32::from_rgb(26, 28, 38);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(32, 35, 48);
pub const BG_HOVER: Color32 = Color32::from_rgb(40, 43, 58);
pub const BG_INPUT: Color32 = Color32::from_rgb(18, 20, 28);
pub const BG_HEADER: Color32 = Color32::from_rgb(22, 24, 33);

// Keep old names as aliases for backward compat during transition
pub const BG_DARK: Color32 = BG_BASE;
pub const BG_PANEL: Color32 = BG_SIDEBAR;
pub const BG_CARD: Color32 = BG_SURFACE;
pub const BG_CARD_HOVER: Color32 = BG_HOVER;

// ── Accent Colors ──────────────────────────────────────────────────────────
pub const ACCENT_GREEN: Color32 = Color32::from_rgb(72, 199, 142);
pub const ACCENT_GREEN_HOVER: Color32 = Color32::from_rgb(92, 215, 160);
pub const ACCENT_GREEN_DIM: Color32 = Color32::from_rgb(52, 160, 115);

pub const ACCENT_BLUE: Color32 = Color32::from_rgb(79, 172, 254);
pub const ACCENT_BLUE_HOVER: Color32 = Color32::from_rgb(110, 190, 255);

pub const ACCENT_RED: Color32 = Color32::from_rgb(235, 87, 87);
pub const ACCENT_RED_HOVER: Color32 = Color32::from_rgb(245, 120, 120);

pub const ACCENT_ORANGE: Color32 = Color32::from_rgb(242, 175, 41);
pub const ACCENT_PURPLE: Color32 = Color32::from_rgb(160, 120, 240);

// Keep old names as aliases
pub const GREEN_PRIMARY: Color32 = ACCENT_GREEN;
pub const GREEN_HOVER: Color32 = ACCENT_GREEN_HOVER;
pub const GREEN_DARK: Color32 = ACCENT_GREEN_DIM;
pub const BLUE_PRIMARY: Color32 = ACCENT_BLUE;
pub const BLUE_HOVER: Color32 = ACCENT_BLUE_HOVER;
pub const RED_PRIMARY: Color32 = ACCENT_RED;
pub const RED_HOVER: Color32 = ACCENT_RED_HOVER;
pub const ORANGE_PRIMARY: Color32 = ACCENT_ORANGE;
pub const PURPLE_PRIMARY: Color32 = ACCENT_PURPLE;

// ── Text Colors ────────────────────────────────────────────────────────────
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(225, 228, 240);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(148, 155, 180);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(90, 95, 115);

// ── Border Colors ──────────────────────────────────────────────────────────
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(40, 43, 55);
pub const BORDER_DEFAULT: Color32 = Color32::from_rgb(52, 56, 72);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(70, 75, 95);

// Keep old names
pub const BORDER_COLOR: Color32 = BORDER_DEFAULT;
pub const BORDER_LIGHT: Color32 = BORDER_STRONG;

// ── Layout Constants ───────────────────────────────────────────────────────
pub const SIDEBAR_WIDTH: f32 = 210.0;
pub const CARD_ROUNDING: f32 = 10.0;
pub const BUTTON_ROUNDING: f32 = 8.0;
pub const INPUT_ROUNDING: f32 = 8.0;
pub const CONTENT_PADDING: f32 = 20.0;
pub const SECTION_SPACING: f32 = 16.0;
pub const CARD_SPACING: f32 = 8.0;

// ── Apply Theme ────────────────────────────────────────────────────────────

pub fn apply_theme(ctx: &egui::Context) {
    let mut style = Style::default();
    let mut visuals = Visuals::dark();

    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.panel_fill = BG_BASE;
    visuals.window_fill = BG_SURFACE;
    visuals.extreme_bg_color = BG_INPUT;

    // Non-interactive widgets
    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_SECONDARY);
    visuals.widgets.noninteractive.rounding = Rounding::same(CARD_ROUNDING);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);

    // Inactive (not hovered)
    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.rounding = Rounding::same(BUTTON_ROUNDING);
    visuals.widgets.inactive.bg_stroke = Stroke::new(0.5, BORDER_SUBTLE);

    // Hovered
    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.rounding = Rounding::same(BUTTON_ROUNDING);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_DEFAULT);

    // Active (pressed)
    visuals.widgets.active.bg_fill = ACCENT_GREEN.linear_multiply(0.8);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.rounding = Rounding::same(BUTTON_ROUNDING);

    // Selection
    visuals.selection.bg_fill = ACCENT_GREEN.linear_multiply(0.2);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT_GREEN);

    // Window
    visuals.window_rounding = Rounding::same(12.0);
    visuals.window_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0.0, 4.0].into(),
        blur: 16.0,
        spread: 0.0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, 60),
    };

    style.visuals = visuals;

    // Spacing
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(14.0, 7.0);
    style.spacing.window_margin = egui::Margin::same(16.0);
    style.spacing.indent = 20.0;

    // Text styles with better hierarchy
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(24.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        ),
        (
            TextStyle::Button,
            FontId::new(13.5, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(11.0, FontFamily::Proportional),
        ),
    ]
    .into();

    ctx.set_style(style);
}

// ── Button Constructors ────────────────────────────────────────────────────

/// Primary action button (green)
pub fn primary_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(
        egui::RichText::new(text)
            .color(Color32::from_rgb(15, 17, 23))
            .strong()
            .size(13.0),
    )
    .fill(ACCENT_GREEN)
    .rounding(Rounding::same(BUTTON_ROUNDING))
    .min_size(Vec2::new(0.0, 34.0))
    .stroke(Stroke::NONE)
}

/// Destructive action button (red)
pub fn danger_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(text).color(ACCENT_RED).size(13.0))
        .fill(ACCENT_RED.linear_multiply(0.1))
        .rounding(Rounding::same(BUTTON_ROUNDING))
        .min_size(Vec2::new(0.0, 34.0))
        .stroke(Stroke::new(1.0, ACCENT_RED.linear_multiply(0.3)))
}

/// Secondary / outline button
pub fn secondary_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(text).color(TEXT_PRIMARY).size(13.0))
        .fill(BG_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER_DEFAULT))
        .rounding(Rounding::same(BUTTON_ROUNDING))
        .min_size(Vec2::new(0.0, 34.0))
}

/// Blue accent button
pub fn accent_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(
        egui::RichText::new(text)
            .color(Color32::WHITE)
            .strong()
            .size(13.0),
    )
    .fill(ACCENT_BLUE)
    .rounding(Rounding::same(BUTTON_ROUNDING))
    .min_size(Vec2::new(0.0, 34.0))
    .stroke(Stroke::NONE)
}

// ── Utility Functions ──────────────────────────────────────────────────────

/// Format bytes to human readable
pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

/// Format download count
pub fn format_downloads(count: u64) -> String {
    if count < 1_000 {
        format!("{}", count)
    } else if count < 1_000_000 {
        format!("{:.1}K", count as f64 / 1_000.0)
    } else {
        format!("{:.1}M", count as f64 / 1_000_000.0)
    }
}

/// Draw a section header with improved styling
pub fn section_header(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(title)
            .size(16.0)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(4.0);
    // Subtle gradient-like separator
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::ZERO, BORDER_SUBTLE);
    ui.add_space(8.0);
}

/// Page title with large heading
pub fn page_title(ui: &mut egui::Ui, title: &str) {
    ui.label(
        egui::RichText::new(title)
            .size(22.0)
            .strong()
            .color(TEXT_PRIMARY),
    );
}

/// Page title with subtitle
pub fn page_header(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.vertical(|ui| {
        ui.label(
            egui::RichText::new(title)
                .size(22.0)
                .strong()
                .color(TEXT_PRIMARY),
        );
        if !subtitle.is_empty() {
            ui.label(
                egui::RichText::new(subtitle)
                    .size(13.0)
                    .color(TEXT_SECONDARY),
            );
        }
    });
}

/// Draw a progress bar with modern styling
pub fn progress_bar(ui: &mut egui::Ui, progress: f32, label: &str) {
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), egui::Sense::hover());
    let painter = ui.painter();

    // Background track
    painter.rect_filled(rect, Rounding::same(6.0), BG_INPUT);

    // Fill bar
    let fill_width = rect.width() * progress.clamp(0.0, 1.0);
    let fill_rect = egui::Rect::from_min_size(rect.min, Vec2::new(fill_width, rect.height()));
    painter.rect_filled(fill_rect, Rounding::same(6.0), ACCENT_GREEN);

    // Text label
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::new(11.0, FontFamily::Proportional),
        Color32::WHITE,
    );
}
