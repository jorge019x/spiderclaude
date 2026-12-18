#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod app;
mod config;
mod customize;
mod glass;
mod md;
mod media;
mod theme;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1)).map(PathBuf::from);

    let open_thread: Option<u64> = args.iter().position(|a| a == "--thread").and_then(|i| args.get(i + 1)).and_then(|s| s.parse().ok());
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Glass Code")
        .with_inner_size([1100.0, 780.0])
        .with_min_inner_size([400.0, 360.0])
        .with_transparent(true);
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    #[cfg(target_os = "macos")]
    if screenshot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    eframe::run_native("Glass Code", options, Box::new(move |cc| {
        let mut a = app::GlassApp::new(cc, screenshot.clone());
        if open_thread.is_some() {
            a.current = open_thread;
        }
        Ok(Box::new(a))
    }))
}
