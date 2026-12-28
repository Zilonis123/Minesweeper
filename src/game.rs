
pub mod minesweeper {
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
        }
    }
    pub struct Game {
        pub width: usize,
        pub height: usize,
        pub grid: Vec<Vec<Cell>>
    }

    impl Game {
        pub fn new() -> Self {

        

            let grid = Game::generate_new_grid(9,9);
            Self {
                width: 9,
                height: 9,
                grid: grid
            }

            
        }

        fn generate_new_grid(width: usize, height: usize) -> Vec<Vec<Cell>> {
            let mut grid = Vec::new();
            for i in 0..height {
                let mut row = Vec::new();
                for j in 0..width {


                    // place mines
                    // TODO:

                    let new_cell = Cell::new(i,j,false);
                    row.push(new_cell);
                }
                grid.push(row);
            }

            grid
        }

        
    }
}