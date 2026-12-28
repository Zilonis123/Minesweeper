
pub mod minesweeper {

    use rand::seq::IteratorRandom;


    #[derive(Copy, Clone)]
    pub struct Cell {
        pub row: usize,
        pub col: usize,
        pub bomb: bool,
        pub flag: bool,
        pub revealed: bool,
        pub number: u8
    }

    impl Cell {
        fn new(row: usize, col: usize, bomb: bool) -> Self {
            Self {
                row, col, bomb, flag: false, revealed: false, number: 0
            }
        }

        pub fn flag(&mut self, game: &mut Game) {
            self.flag = !self.flag;
            game.grid[self.row][self.col] = *self;
            if self.flag {
                game.flags += 1;
            } else {
                game.flags -= 1;
            }
        }

        fn get_neighbors(&self, game: &mut Game) -> Vec<Cell> {
            let mut neighbors: Vec<Cell> = Vec::new();

            // rows
            if self.row != 0 {
                neighbors.push(game.grid[self.row-1][self.col]);
                if self.col != 0 {
                    neighbors.push(game.grid[self.row-1][self.col-1]);
                }
                if self.col != game.width-1 {
                    neighbors.push(game.grid[self.row-1][self.col+1]);
                }
            }

            if self.row != game.height-1 {
                neighbors.push(game.grid[self.row+1][self.col]);
                if self.col != 0 {
                    neighbors.push(game.grid[self.row+1][self.col-1]);
                }
                if self.col != game.width-1 {
                    neighbors.push(game.grid[self.row+1][self.col+1]);
                }
            }

            if self.col != 0 {
                neighbors.push(game.grid[self.row][self.col-1]);
            }
            if self.col != game.width-1 {
                neighbors.push(game.grid[self.row][self.col+1]);
            }

            // columns
            

            

            neighbors
        }
    }
    pub struct Game {
        pub width: usize,
        pub height: usize,
        pub grid: Vec<Vec<Cell>>,
        pub bombs: usize,
        pub game_over: bool,
        pub flags: u32
    }

    impl Game {
        pub fn new() -> Self {

            const BOMBS: usize = 10;

            let grid = Game::generate_new_grid(9,9, BOMBS);
            Self {
                width: 9,
                height: 9,
                grid: grid,
                bombs: BOMBS,
                game_over: false,
                flags: 0
            }

            
        }

        pub fn reveal(&mut self, row: usize, col: usize) {

            let mut cell = self.grid[row][col];
            cell.revealed = true;

            if cell.bomb && !self.game_over {
                self.game_over = true;
                for i in 0..self.height {
                    for j in 0..self.width {
                        self.reveal(i, j);
                    }
                }
                return
            }

            let neighbors: Vec<Cell> = cell.get_neighbors(self);
            // count neighboring bombs
            let neighboring_bombs = neighbors.iter()
            .filter(|neighbor| neighbor.bomb)
            .count();
            
            if neighboring_bombs > 0 {
                cell.number = neighboring_bombs as u8;
                self.grid[row][col] = cell;
            } else {
                self.grid[row][col] = cell;
                for neighbor in neighbors.iter().filter(|n| !n.bomb) {
                    if !neighbor.revealed {
                        self.reveal(neighbor.row, neighbor.col);
                    }
                }
            }
        }

        fn generate_new_grid(width: usize, height: usize, bombs: usize) -> Vec<Vec<Cell>> {
            let mut grid = Vec::new();
            for i in 0..height {
                let mut row = Vec::new();
                for j in 0..width {
                    let new_cell = Cell::new(i,j,false);
                    row.push(new_cell);
                }
                grid.push(row);
            }

            // Choose set amount of bombs randomly placed
            let bombs = Game::choose_random(&mut grid, bombs);
            for bomb in bombs {
                bomb.bomb = true;
            }

            grid
        }

        fn choose_random<T>(grid: &mut [Vec<T>], x: usize) -> Vec<&mut T> {
            grid.iter_mut()
            .flatten()
            .sample(&mut rand::rng(), x)
        }

        
    }
}