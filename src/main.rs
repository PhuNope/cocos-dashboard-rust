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
//! Add `--screenshot-engines` to capture the Engines / Editor setup tab instead.

mod infra;
mod model;
mod ports;
mod service;
mod ui;
mod update_infra;
mod update_model;
mod update_service;

use std::path::PathBuf;

use ui::{DashboardApp, Tab};

fn screenshot_options(args: &[String]) -> (Option<PathBuf>, Tab) {
    let screenshot = args.iter().position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1)).map(PathBuf::from);
    let tab = if screenshot.is_some() && args.iter().any(|a| a == "--screenshot-engines") {
        Tab::Engines
    } else {
        Tab::Projects
    };
    (screenshot, tab)
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let (screenshot, initial_tab) = screenshot_options(&args);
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
        Box::new(move |cc| Ok(Box::new(DashboardApp::new(&cc.egui_ctx, screenshot, initial_tab)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_tab_is_explicit_and_does_not_change_normal_startup() {
        let args = |values: &[&str]| values.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (path, tab) = screenshot_options(&args(&["dashboard", "--screenshot-engines"]));
        assert!(path.is_none() && tab == Tab::Projects);
        let (path, tab) = screenshot_options(&args(&["dashboard", "--screenshot", "a.png"]));
        assert!(path == Some(PathBuf::from("a.png")) && tab == Tab::Projects);
        let (path, tab) = screenshot_options(&args(&["dashboard", "--screenshot", "b.png", "--screenshot-engines"]));
        assert!(path == Some(PathBuf::from("b.png")) && tab == Tab::Engines);
    }
}
