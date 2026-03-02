use egui::{Color32, FontFamily, FontId, Pos2, Rect, Rounding, Stroke, Vec2};
use std::time::Instant;

/// Toast notification types
#[derive(Debug, Clone, PartialEq)]
pub enum ToastKind {
    Success,
    Error,
    Warning,
    Info,
}

impl ToastKind {
    pub fn color(&self) -> Color32 {
        match self {
            ToastKind::Success => Color32::from_rgb(72, 199, 142),
            ToastKind::Error => Color32::from_rgb(235, 87, 87),
            ToastKind::Warning => Color32::from_rgb(242, 175, 41),
            ToastKind::Info => Color32::from_rgb(79, 172, 254),
        }
    }

    pub fn icon(&self) -> &str {
        match self {
            ToastKind::Success => "OK",
            ToastKind::Error => "!!",
            ToastKind::Warning => "!?",
            ToastKind::Info => "ii",
        }
    }

    pub fn bg_color(&self) -> Color32 {
        match self {
            ToastKind::Success => Color32::from_rgba_premultiplied(72, 199, 142, 20),
            ToastKind::Error => Color32::from_rgba_premultiplied(235, 87, 87, 20),
            ToastKind::Warning => Color32::from_rgba_premultiplied(242, 175, 41, 20),
            ToastKind::Info => Color32::from_rgba_premultiplied(79, 172, 254, 20),
        }
    }
}

/// A single toast notification
#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub kind: ToastKind,
    pub created_at: Instant,
    pub duration_secs: f32,
}

impl Toast {
    pub fn new(message: impl Into<String>, kind: ToastKind) -> Self {
        let duration_secs = match kind {
            ToastKind::Success => 3.0,
            ToastKind::Error => 6.0,
            ToastKind::Warning => 5.0,
            ToastKind::Info => 4.0,
        };
        Self {
            message: message.into(),
            kind,
            created_at: Instant::now(),
            duration_secs,
        }
    }

    pub fn is_expired(&self) -> bool {
        self.created_at.elapsed().as_secs_f32() > self.duration_secs
    }

    /// Returns 0.0..1.0 progress through the toast's lifetime
    pub fn progress(&self) -> f32 {
        (self.created_at.elapsed().as_secs_f32() / self.duration_secs).clamp(0.0, 1.0)
    }

    /// Returns opacity for fade-in/fade-out animation
    pub fn opacity(&self) -> f32 {
        let progress = self.progress();
        if progress < 0.1 {
            // Fade in
            progress / 0.1
        } else if progress > 0.85 {
            // Fade out
            1.0 - (progress - 0.85) / 0.15
        } else {
            1.0
        }
    }
}

/// Manages a queue of toast notifications
#[derive(Default)]
pub struct ToastManager {
    pub toasts: Vec<Toast>,
}

impl ToastManager {
    pub fn success(&mut self, message: impl Into<String>) {
        self.toasts.push(Toast::new(message, ToastKind::Success));
    }

    pub fn error(&mut self, message: impl Into<String>) {
        self.toasts.push(Toast::new(message, ToastKind::Error));
    }

    pub fn warning(&mut self, message: impl Into<String>) {
        self.toasts.push(Toast::new(message, ToastKind::Warning));
    }

    pub fn info(&mut self, message: impl Into<String>) {
        self.toasts.push(Toast::new(message, ToastKind::Info));
    }

    /// Remove expired toasts
    pub fn cleanup(&mut self) {
        self.toasts.retain(|t| !t.is_expired());
    }

    /// Returns true if there are active toasts (caller should request repaint)
    pub fn has_active(&self) -> bool {
        !self.toasts.is_empty()
    }

    /// Draw all active toasts overlaid on the screen
    pub fn draw(&mut self, ctx: &egui::Context) {
        self.cleanup();

        if self.toasts.is_empty() {
            return;
        }

        // Request repaint for animation
        ctx.request_repaint();

        let screen = ctx.screen_rect();
        let toast_width = 380.0_f32;
        let toast_height = 52.0_f32;
        let margin = 16.0_f32;
        let spacing = 8.0_f32;

        // Draw from bottom-right corner
        let area = egui::Area::new(egui::Id::new("toast_overlay"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(0.0, 0.0))
            .interactable(false);

        area.show(ctx, |ui| {
            let painter = ui.painter();

            for (i, toast) in self.toasts.iter().enumerate() {
                let opacity = toast.opacity();
                if opacity <= 0.0 {
                    continue;
                }

                let y_offset =
                    screen.max.y - margin - (i as f32 * (toast_height + spacing)) - toast_height;

                let toast_rect = Rect::from_min_size(
                    Pos2::new(screen.max.x - toast_width - margin, y_offset),
                    Vec2::new(toast_width, toast_height),
                );

                let accent = toast.kind.color();
                let alpha = (opacity * 240.0) as u8;

                // Background with slight transparency
                let bg = Color32::from_rgba_unmultiplied(28, 30, 40, alpha);
                painter.rect_filled(toast_rect, Rounding::same(10.0), bg);

                // Left accent stripe
                let stripe_rect = Rect::from_min_size(toast_rect.min, Vec2::new(4.0, toast_height));
                painter.rect_filled(
                    stripe_rect,
                    Rounding {
                        nw: 10.0,
                        sw: 10.0,
                        ne: 0.0,
                        se: 0.0,
                    },
                    Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha),
                );

                // Border
                painter.rect_stroke(
                    toast_rect,
                    Rounding::same(10.0),
                    Stroke::new(
                        1.0,
                        Color32::from_rgba_unmultiplied(60, 63, 80, (opacity * 150.0) as u8),
                    ),
                );

                // Icon
                let icon_color =
                    Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha);
                painter.text(
                    Pos2::new(toast_rect.min.x + 20.0, toast_rect.center().y),
                    egui::Align2::CENTER_CENTER,
                    toast.kind.icon(),
                    FontId::new(13.0, FontFamily::Monospace),
                    icon_color,
                );

                // Message text
                let text_color = Color32::from_rgba_unmultiplied(220, 222, 235, alpha);
                painter.text(
                    Pos2::new(toast_rect.min.x + 40.0, toast_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    &toast.message,
                    FontId::new(13.0, FontFamily::Proportional),
                    text_color,
                );

                // Progress bar at bottom
                let progress_width = (toast_rect.width() - 8.0) * (1.0 - toast.progress());
                let progress_rect = Rect::from_min_size(
                    Pos2::new(toast_rect.min.x + 4.0, toast_rect.max.y - 2.5),
                    Vec2::new(progress_width, 2.0),
                );
                painter.rect_filled(
                    progress_rect,
                    Rounding::same(1.0),
                    Color32::from_rgba_unmultiplied(
                        accent.r(),
                        accent.g(),
                        accent.b(),
                        (opacity * 120.0) as u8,
                    ),
                );
            }
        });
    }
}
