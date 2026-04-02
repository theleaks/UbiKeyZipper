#![windows_subsystem = "windows"]

use eframe::egui;
use ubikeyzipper::app::UbiKeyZipperApp;
use ubikeyzipper::ui::theme;

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([600.0, 400.0])
            .with_title("UbiKeyZipper"),
        ..Default::default()
    };

    eframe::run_native(
        "UbiKeyZipper",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(theme::dark_theme());
            Ok(Box::new(UbiKeyZipperApp::new(cc)))
        }),
    )
}
