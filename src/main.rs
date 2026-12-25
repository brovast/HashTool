#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod hash;
mod report;

use app::HashToolApp;
use cpui::{Bitmap, Options};

fn main() -> Result<(), cpui::Error> {
    let logo = load_logo();
    let mut options = Options::new("HashTool - 哈希值提取工具")
        .size(1120, 820)
        .min_size(980, 720)
        .decorations(false)
        .centered();
    if let Some(icon) = logo.clone() {
        options = options.icon(icon);
    }
    cpui::run(options, HashToolApp::new(logo))
}

fn load_logo() -> Option<Bitmap> {
    Bitmap::from_png(include_bytes!("../assets/app.png")).ok()
}
