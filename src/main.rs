#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::{egui, App, Frame};
use egui::{CentralPanel, Ui};

pub mod game;
use crate::game::minesweeper;

struct MyApp {
    label_text: String,
    button_clicks: u32,
    game: minesweeper::Game
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            label_text: "Hello, egui!".to_owned(),
            button_clicks: 0,
            game: minesweeper::Game::new()
        }
    }
}

impl MyApp {
    fn draw_board(&mut self, ui: &mut egui::Ui) {
        egui::Grid::new("board")
        .spacing([2.0, 2.0])
        .min_col_width(0.0)
        .show(ui, |ui| {
            for row in 0..self.game.height {
                for col in 0..self.game.width {
                    
                    let mut cell = self.game.grid[row][col];
                    let button_text: &str;
                    let button_color: egui::Color32;
                    if cell.flag {
                        button_text = "!";
                        button_color = egui::Color32::RED;
                    } else {
                        button_text = "";
                        button_color = egui::Color32::WHITE;
                    }

                    let text = egui::RichText::new(button_text).color(button_color);

                    let button = egui::Button::new(text).min_size(egui::vec2(30.0, 30.0));

                    if ui.add(button).clicked() {
                        cell.flag(&mut self.game);
                    }

                    
                }
                ui.end_row(); // start the next row
            }
        });
        
    }
}

impl App for MyApp {
    

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut Frame) {

        egui::CentralPanel::default().show(ui, |ui| {

            let cell = 30.0;
            let gap = 2.0;
            let cols = self.game.width as f32;
            let rows = self.game.height as f32;

            let board_size = egui::vec2(
                cols * cell + (cols - 1.0) * gap,
                rows * cell + (rows - 1.0) * gap,
            );
            let rect = egui::Rect::from_center_size(ui.max_rect().center(), board_size);

            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                self.draw_board(ui);
            });
        });
    }
}

fn main() -> eframe::Result<()> {

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([500.0, 500.0]),
        // Set initial window size
       ..Default::default() // Use default values for other options
    };


    eframe::run_native(
        "Minesweeper", // Window title
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )

}
