mod app;
mod core;
mod ui;
mod utils;

use tracing_subscriber::EnvFilter;

fn main() -> eframe::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("minecraft_rabbit=info")),
        )
        .init();

    tracing::info!("Starting Minecraft Rabbit v{}", env!("CARGO_PKG_VERSION"));

    // Ensure data directories exist
    let _ = utils::paths::data_dir();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Minecraft Rabbit")
            .with_inner_size([1100.0, 700.0])
            .with_min_inner_size([800.0, 500.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Minecraft Rabbit",
        options,
        Box::new(|_cc| {
            Ok(Box::new(app::App::new()))
        }),
    )
}
