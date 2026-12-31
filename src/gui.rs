use eframe::{App, Frame, egui};
use crate::logic::{brain::solver::hint, brain::solver::Move, brain::solver::Action, game::minesweeper};

// Board
const CELL_SIZE: f32 = 44.0; // largest size; cells shrink to fit the window
const MIN_CELL_SIZE: f32 = 20.0;
const CELL_GAP: f32 = 3.0;
const CELL_RADIUS: u8 = 6;

// Space around the board
const SECTION_SPACING: f32 = 12.0;
const MARGIN: i8 = 20;
const EXTRA_HEIGHT: f32 = 200.0; // room for the header, buttons and sliders
const MIN_WIDTH: f32 = 320.0;

// Window colors
const BACKGROUND_COLOR: egui::Color32 = egui::Color32::from_rgb(28, 32, 40);
const TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(225, 230, 238);

// Cell colors
const HIDDEN_COLOR_1: egui::Color32 = egui::Color32::from_rgb(92, 112, 140);
const HIDDEN_COLOR_2: egui::Color32 = egui::Color32::from_rgb(84, 103, 130);
const REVEALED_COLOR_1: egui::Color32 = egui::Color32::from_rgb(226, 230, 236);
const REVEALED_COLOR_2: egui::Color32 = egui::Color32::from_rgb(214, 219, 227);
const MINE_CELL_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 80, 70);
const MINE_COLOR: egui::Color32 = egui::Color32::from_rgb(30, 30, 30);
const FLAG_COLOR: egui::Color32 = egui::Color32::from_rgb(235, 64, 52);
const POLE_COLOR: egui::Color32 = egui::Color32::from_rgb(25, 25, 25);

// Hint outlines
const HINT_DIG_COLOR: egui::Color32 = egui::Color32::from_rgb(80, 220, 120);
const HINT_FLAG_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 205, 60);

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

/// A large number with a small caption under it.
fn draw_counter(ui: &mut egui::Ui, align: egui::Align, caption: &str, value: String) {
    ui.with_layout(egui::Layout::top_down(align), |ui| {
        ui.label(egui::RichText::new(value).size(26.0).strong());
        ui.label(egui::RichText::new(caption).size(12.0).weak());
    });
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
            1 => egui::Color32::from_rgb(30, 90, 200),
            2 => egui::Color32::from_rgb(35, 125, 60),
            3 => egui::Color32::from_rgb(200, 45, 45),
            4 => egui::Color32::from_rgb(105, 50, 160),
            5 => egui::Color32::from_rgb(150, 75, 20),
            6 => egui::Color32::from_rgb(0, 120, 130),
            _ => egui::Color32::from_rgb(40, 40, 40),
        }
    }

    fn draw_board(&mut self, ui: &mut egui::Ui, cell_size: f32) {
        egui::Grid::new("board")
            .spacing([CELL_GAP, CELL_GAP])
            .min_col_width(0.0)
            .min_row_height(0.0)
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

                        let text = egui::RichText::new(button_text).color(button_color)
                            .size(cell_size * 0.55)
                            .strong();

                        let button = egui::Button::new(text)
                            .min_size(egui::vec2(cell_size, cell_size))
                            .fill(background_color)
                            .corner_radius(CELL_RADIUS)
                            .stroke(egui::Stroke::NONE);

                        let response = ui.add(button);

                        // draw the icons on top of the button
                        if cell.revealed && cell.bomb {
                            draw_mine(ui.painter(), response.rect);
                        } else if !cell.revealed && cell.flag {
                            draw_flag(ui.painter(), response.rect);
                        }


                        // if game is solved then darken everygrid and disallow input
                        if self.game.is_solved() {
                            ui.painter()
                            .rect_filled(response.rect, CELL_RADIUS, egui::Color32::from_black_alpha(90));
                            continue;
                        }

                        // outline hinted cells: green means dig, yellow means flag
                        for m in &self.hints {
                            if m.row == cell.row && m.col == cell.col {
                                let color = if m.action == Action::Flag {HINT_FLAG_COLOR} else {HINT_DIG_COLOR};
                                ui.painter().rect_stroke(
                                    response.rect,
                                    CELL_RADIUS,
                                    egui::Stroke::new(3.0_f32, color),
                                    egui::StrokeKind::Inside,
                                );
                            }
                        }

                        if response.clicked() && !cell.flag && !self.game.game_over {
                            if cell.revealed {
                                self.game.reveal_neighbors(row, col);
                            } else {
                                self.game.reveal(row, col);
                            }
                            self.hints = vec![];
                        }

                        else if response.secondary_clicked() && !self.game.game_over && !cell.revealed {
                            cell.flag(&mut self.game);
                            self.hints = vec![];
                        }

                        else if response.hovered() && !cell.revealed && !self.game.game_over {
                            ui.painter()
                            .rect_filled(response.rect, CELL_RADIUS, egui::Color32::from_white_alpha(40));
                        }



                        

                    }
                    ui.end_row(); // start the next row
                }
            });
    }

    fn draw_controls(&mut self, ui: &mut egui::Ui) {
        let button_size = egui::vec2(120.0, 32.0);

        ui.horizontal(|ui| {
            // center the two buttons
            let buttons_width = button_size.x * 2.0 + ui.spacing().item_spacing.x;
            ui.add_space(((ui.available_width() - buttons_width) / 2.0).max(0.0));

            let mut new_game_button = egui::Button::new("New Game").min_size(button_size);

            // add outline to new game.. to indicate that the game has ended
            if self.game.is_solved() {
                new_game_button = new_game_button.stroke(egui::Stroke::new(2.0, egui::Color32::YELLOW));
            }

            if ui.add(new_game_button).clicked() {
                self.game = minesweeper::Game::new(self.width, self.heigth, self.bombs);
                self.hints = vec![]; // empty the hints
            }

            let hint_button = egui::Button::new("Hint").min_size(button_size);
            if ui.add_enabled(!self.game.game_over && !self.game.is_solved(), hint_button).clicked() {
                self.hints = hint(&self.game.grid);
            }
        });

        ui.add_space(SECTION_SPACING);

        // these apply to the next game
        let max_bombs = self.width * self.heigth / 4;
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - 260.0) / 2.0).max(0.0));
            egui::Grid::new("settings").num_columns(2).show(ui, |ui| {
                ui.spacing_mut().slider_width = 150.0;

                ui.label("Width");
                ui.add(egui::Slider::new(&mut self.width, 5..=30));
                ui.end_row();

                ui.label("Height");
                ui.add(egui::Slider::new(&mut self.heigth, 5..=13));
                ui.end_row();

                ui.label("Bombs");
                ui.add(egui::Slider::new(&mut self.bombs, 5..=max_bombs));
                ui.end_row();
            });
        });
    }
}


impl App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut Frame) {
        let frame = egui::Frame::new()
            .fill(BACKGROUND_COLOR)
            .inner_margin(MARGIN);

        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            *ui.visuals_mut() = egui::Visuals::dark();
            ui.visuals_mut().override_text_color = Some(TEXT_COLOR);

            let cols = self.game.width as f32;
            let rows = self.game.height as f32;

            // the biggest cell that still fits the window
            let available = ui.available_size();
            let fit_width = (available.x - (cols - 1.0) * CELL_GAP) / cols;
            let fit_height = (available.y - EXTRA_HEIGHT - (rows - 1.0) * CELL_GAP) / rows;
            let cell_size = fit_width.min(fit_height).clamp(MIN_CELL_SIZE, CELL_SIZE);

            let board_width = cols * cell_size + (cols - 1.0) * CELL_GAP;
            let board_height = rows * cell_size + (rows - 1.0) * CELL_GAP;
            let size = egui::vec2(board_width.max(MIN_WIDTH), board_height + EXTRA_HEIGHT);

            let rect = egui::Rect::from_center_size(ui.max_rect().center(), size);

            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                // Flags on the left, bombs on the right
                ui.columns(2, |columns| {
                    draw_counter(&mut columns[0], egui::Align::Min, "FLAGS", self.game.flags.to_string());
                    draw_counter(&mut columns[1], egui::Align::Max, "BOMBS", self.game.bombs.to_string());
                });

                ui.add_space(SECTION_SPACING);
                ui.horizontal(|ui| {
                    // center boards that are narrower than the controls
                    ui.add_space(((ui.available_width() - board_width) / 2.0).max(0.0));
                    self.draw_board(ui, cell_size);
                });
                ui.add_space(SECTION_SPACING);

                self.draw_controls(ui);
            });
        });
    }
}


pub fn window_size(game: &minesweeper::Game) -> egui::Vec2 {
    let padding = 2.0 * MARGIN as f32;

    let step = CELL_SIZE + CELL_GAP;
    let width = game.width as f32 * step - CELL_GAP;
    let height = game.height as f32 * step - CELL_GAP + EXTRA_HEIGHT;

    egui::vec2(width.max(MIN_WIDTH) + padding, height + padding)
}