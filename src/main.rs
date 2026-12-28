#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod gui;
pub mod logic;
use eframe::{egui};

fn main() -> eframe::Result<()> {
    let app = gui::MyApp::default();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(gui::window_size(&app.game)),
        ..Default::default()
    };

    eframe::run_native("Minesweeper", options, Box::new(|_cc| Ok(Box::new(app))))
}