use eframe::{App, Frame, egui};
use crate::logic::{brain::solver::hint, brain::solver::Move, brain::solver::Action, game::minesweeper};

// Board
const CELL_SIZE: f32 = 50.0;
const CELL_GAP: f32 = 0.0;

// Space around the board
const SECTION_SPACING: f32 = 8.0;
const EXTRA_HEIGHT: f32 = 70.0; // room for the labels and the New Game button

// Cell colors
const HIDDEN_COLOR_1: egui::Color32 = egui::Color32::GRAY;
const HIDDEN_COLOR_2: egui::Color32 = egui::Color32::LIGHT_GRAY;
const REVEALED_COLOR_1: egui::Color32 = egui::Color32::from_rgb(154, 194, 201); // Light blue
const REVEALED_COLOR_2: egui::Color32 = egui::Color32::from_rgb(138, 161, 177); // Cool Steel
const MINE_CELL_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 80, 70);
const MINE_COLOR: egui::Color32 = egui::Color32::from_rgb(30, 30, 30);
const FLAG_COLOR: egui::Color32 = egui::Color32::from_rgb(210, 30, 30);
const POLE_COLOR: egui::Color32 = egui::Color32::from_rgb(40, 40, 40);

    

/// Draws a mine: a black ball with spikes and a small shine.
fn draw_mine(painter: &egui::Painter, rect: egui::Rect) {
    let center = rect.center();
    let size = rect.width();
    let spike = egui::Stroke::new(size * 0.06, MINE_COLOR);

    // four lines through the center make eight spikes
    for i in 0..4 {
        let angle = i as f32 * std::f32::consts::FRAC_PI_4;
        let offset = egui::vec2(angle.cos(), angle.sin()) * size * 0.34;
        painter.line_segment([center - offset, center + offset], spike);
    }

    painter.circle_filled(center, size * 0.23, MINE_COLOR);
    let shine = center - egui::vec2(size * 0.08, size * 0.08);
    painter.circle_filled(shine, size * 0.06, egui::Color32::WHITE);
}

/// Draws a flag: a pole on a base with a red triangle.
fn draw_flag(painter: &egui::Painter, rect: egui::Rect) {
    let size = rect.width();
    // a point inside the cell, where (0, 0) is top left and (1, 1) bottom right
    let at = |x: f32, y: f32| rect.min + egui::vec2(x, y) * size;

    painter.line_segment(
        [at(0.56, 0.20), at(0.56, 0.76)],
        egui::Stroke::new(size * 0.06, POLE_COLOR),
    );
    painter.line_segment(
        [at(0.36, 0.78), at(0.76, 0.78)],
        egui::Stroke::new(size * 0.09, POLE_COLOR),
    );
    painter.add(egui::Shape::convex_polygon(
        vec![at(0.58, 0.18), at(0.58, 0.50), at(0.24, 0.34)],
        FLAG_COLOR,
        egui::Stroke::NONE,
    ));
}

pub struct MyApp {
    pub game: minesweeper::Game,
    bombs: usize,
    width: usize,
    heigth: usize,
    hints: Vec<Move>
}

impl Default for MyApp {
    fn default() -> Self {
        let bombs = 20;
        let width = 18;
        let heigth = 10;
        Self {
            game: minesweeper::Game::new(width, heigth, bombs),
            bombs,
            width,
            heigth,
            hints: vec![]
        }
    }
}

impl MyApp {
    fn get_color_of_cell(&self, number: u8) -> egui::Color32 {
        match number {
            1 => egui::Color32::BLACK,
            2 => egui::Color32::BLUE,
            3 => egui::Color32::ORANGE,
            4 => egui::Color32::RED,
            5 => egui::Color32::DARK_BLUE,
            6 => egui::Color32::GREEN,
            _ => egui::Color32::WHITE,
        }
    }

    fn draw_board(&mut self, ui: &mut egui::Ui) {
        egui::Grid::new("board")
            .spacing([CELL_GAP, CELL_GAP])
            .min_col_width(0.0)
            .show(ui, |ui| {
                for row in 0..self.game.height {
                    for col in 0..self.game.width {
                        let mut cell = self.game.grid[row][col];
                        let value = cell.number.to_string();
                        let mut button_text = "";
                        let mut button_color = egui::Color32::WHITE;
                        let mut background_color = if (row+col)%2 == 0 {HIDDEN_COLOR_1} else {HIDDEN_COLOR_2};

                        if cell.revealed {
                            background_color = if (row+col)%2 == 0 {REVEALED_COLOR_1} else {REVEALED_COLOR_2};
                            if cell.bomb {
                                background_color = MINE_CELL_COLOR;
                            } else if cell.number != 0 {
                                button_text = &value;
                                button_color = self.get_color_of_cell(cell.number);
                            }
                        }

                        // if cell is in hint highlight it
                        let mut cell_is_hint: bool = false;
                        let mut cell_action: Action = Action::Nothing;
                        for m in &self.hints {
                            if m.row == cell.row && m.col == cell.col {
                                cell_is_hint = true;
                                background_color = egui::Color32::LIGHT_YELLOW;
                                // display a flag to let the player know to flag
                                // we do it few lines bellow because response isn't generated
                                if m.action == Action::Flag {
                                    cell_action = Action::Flag
                                }
                            }
                        }

                        let text = egui::RichText::new(button_text).color(button_color)
                            .size(CELL_SIZE * 0.5)
                            .strong();

                        let button = egui::Button::new(text)
                            .min_size(egui::vec2(CELL_SIZE, CELL_SIZE))
                            .fill(background_color)
                            .corner_radius(0)
                            .stroke(egui::Stroke::new(0.5, egui::Color32::DARK_GRAY));

                        let response = ui.add(button);

                        // draw the icons on top of the button
                        if cell.revealed && cell.bomb {
                            draw_mine(ui.painter(), response.rect);
                        } else if (!cell.revealed && cell.flag) || cell_is_hint && cell_action == Action::Flag {
                            draw_flag(ui.painter(), response.rect);
                        }

                        if response.clicked() && !cell.flag && !self.game.game_over {
                            self.game.reveal(row, col);
                            self.hints = vec![];
                        }

                        else if response.secondary_clicked() && !self.game.game_over && !cell.revealed {
                            cell.flag(&mut self.game);
                            self.hints = vec![];
                        }

                        else if response.hovered() && !cell.revealed {
                            ui.painter()
                            .rect_filled(response.rect, 0, egui::Color32::from_white_alpha(100));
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
            let cols = self.game.width as f32;
            let rows = self.game.height as f32;

            let board_width = cols * CELL_SIZE + (cols - 1.0) * CELL_GAP;
            let board_height = rows * CELL_SIZE + (rows - 1.0) * CELL_GAP;
            let size = egui::vec2(board_width, board_height + EXTRA_HEIGHT);

            let rect = egui::Rect::from_center_size(ui.max_rect().center(), size);

            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                // Flags on the left, bombs on the right
                ui.horizontal(|ui| {
                    ui.label(format!("Flags: {}", self.game.flags));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("Bombs: {}", self.game.bombs));
                    });
                });

                ui.add_space(SECTION_SPACING);
                self.draw_board(ui);
                ui.add_space(SECTION_SPACING);

                ui.vertical_centered(|ui| {
                    if ui.button("New Game").clicked() {
                        self.game = minesweeper::Game::new(self.width, self.heigth, self.bombs);
                        self.hints = vec![]; // empty the hints
                    }

                    if ui.button("Hint").clicked() {
                        self.hints = hint(&self.game.grid);
                    }

                    ui.label("Bombs:");
                    let max_bombs = self.game.width * self.game.height / 2;

                    ui.allocate_ui(egui::vec2(200.0, 20.0), |ui| {
                        ui.spacing_mut().slider_width = 150.0;
                        ui.add(egui::Slider::new(&mut self.bombs, 5..=max_bombs));
                        
                    });
                    ui.allocate_ui(egui::vec2(500.0, 20.0), |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().slider_width = 150.0;
                            ui.label("Width:");
                            ui.add(egui::Slider::new(&mut self.width, 5..=30));
                            ui.label("Heigth:");
                            ui.add(egui::Slider::new(&mut self.heigth, 5..=13));
                        });
                    });
                });
            });
        });
    }
}


pub fn window_size(game: &minesweeper::Game) -> egui::Vec2 {
    let padding = 100.0;

    let step = CELL_SIZE + CELL_GAP;
    let width = game.width as f32 * step - CELL_GAP + padding;
    let height = game.height as f32 * step - CELL_GAP + EXTRA_HEIGHT + padding;

    egui::vec2(width.max(250.0), height) // keep room for the slider
}