#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use fortnite_ping_tester::assets::build_app_icon;
use fortnite_ping_tester::ui::FortnitePingApp;
use std::sync::Arc;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 780.0])
            .with_min_inner_size([640.0, 560.0])
            .with_title("Fortnite Ping Tester")
            .with_icon(Arc::new(build_app_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "Fortnite Ping Tester",
        options,
        Box::new(|cc| Ok(Box::new(FortnitePingApp::new(cc)))),
    )
}
