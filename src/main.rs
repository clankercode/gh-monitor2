use gh_monitor2::app;

fn main() -> eframe::Result {
    env_logger::try_init().ok();
    log::info!("Starting gh-monitor2");

    let viewport = egui::ViewportBuilder::default()
        .with_transparent(true)
        .with_always_on_top()
        .with_decorations(false)
        .with_inner_size([360.0, 600.0])
        .with_resizable(true)
        .with_title("gh-monitor2");

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "gh-monitor2",
        native_options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
