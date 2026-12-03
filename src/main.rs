//! Project Dashboard (a separate program): the only way to open the editor. It lists projects,
//! remembers which engine version each one uses, creates projects from data templates, manages
//! engines (installed Cocos Creator versions, custom engine folders) and knows where the editor
//! program is. No sign-in.
//!
//! Layers: `model` (data) ← `service` (use cases, through `ports`) ← `infra` (files, processes)
//! and `ui` (egui). Shared with the editor through `cocos_shared` only (engines, launch contract,
//! theme).
//!
//! `--screenshot <file.png>`: draw ~120 frames, save the window and exit (for checks).

mod infra;
mod model;
mod ports;
mod service;
mod ui;
mod update_infra;
mod update_model;
mod update_service;

use std::path::PathBuf;

use ui::DashboardApp;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1000.0, 640.0])
        .with_min_inner_size([760.0, 460.0])
        .with_title("Project Dashboard");
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "cocos-dashboard",
        options,
        Box::new(move |cc| Ok(Box::new(DashboardApp::new(&cc.egui_ctx, screenshot)))),
    )
}
