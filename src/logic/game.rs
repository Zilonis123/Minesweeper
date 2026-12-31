
pub mod minesweeper {

    use rand::seq::IteratorRandom;


    #[derive(Copy, Clone, Debug, PartialEq)]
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

        pub fn get_neighbors(&self, game: &Game) -> Vec<Cell> {
            let mut neighbors: Vec<Cell> = Vec::with_capacity(8);

            let rows = self.row.saturating_sub(1)..=(self.row + 1).min(game.height - 1);
            let cols = self.col.saturating_sub(1)..=(self.col + 1).min(game.width - 1);

            for row in rows {
                for col in cols.clone() {
                    if (row, col) == (self.row, self.col) {
                        continue;
                    }
                    neighbors.push(game.grid[row][col]);
                }
            }

            neighbors
        }
    }
    #[derive(Debug)]
    pub struct Game {
        pub width: usize,
        pub height: usize,
        pub grid: Vec<Vec<Cell>>,
        pub bombs: usize,
        pub game_over: bool,
        pub flags: u32
    }

    impl Game {
        pub fn new(width: usize, height: usize, bombs: usize) -> Self {
            let grid = Game::generate_new_grid(width,height, bombs);
            Self {
                width,
                height,
                grid: grid,
                bombs: bombs,
                game_over: false,
                flags: 0
            }

            
        }

        pub fn is_solved(&self) -> bool {
            self.grid.iter().flatten().filter(|c| !c.revealed).all(|c| c.bomb)

            // function also returns true if the game has lost and everything is revealed including the bombs.
        }

        pub fn is_first_move(&self) -> bool {
            self.grid.iter().flatten().all(|c| !c.revealed)
        }

        pub fn reveal(&mut self, row: usize, col: usize) {
            let mut cell = self.grid[row][col];

            /* Check if it's the first revealed cell and if it's a bomb then move it to a different place
             so the game doesn't end
             Also if its the first move and it's not a bomb and we click on a tile thats a bomb we have to reveal 
             atleast all of the neighbors except bombs
            */
            let first_move = self.is_first_move();

            if cell.bomb && first_move {
                cell.bomb = false;

                // original minesweeper also does this......
                if !self.grid[0][0].bomb {
                    self.grid[0][0].bomb = true;
                } else {
                    self.bombs -= 1;
                }
            }

            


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

            // count neighboring bombs
            let neighbors: Vec<Cell> = cell.get_neighbors(self);
            
            let neighboring_bombs = neighbors.iter()
            .filter(|neighbor| neighbor.bomb)
            .count();
            
            if neighboring_bombs > 0 {
                cell.number = neighboring_bombs as u8;
                self.grid[row][col] = cell;

                // If its first move reveal its neighbors
                if first_move {
                    neighbors.iter().filter(|n| !n.bomb && !n.revealed).for_each(|c| {self.reveal(c.row, c.col);});
                }
            } else {
                self.grid[row][col] = cell;
                neighbors.iter().filter(|n| !n.bomb && !n.revealed).for_each(|c| {self.reveal(c.row, c.col);});
            }

            
        }

        pub fn reveal_neighbors(&mut self, row: usize, col: usize) {
            let cell = self.grid[row][col];
            if !cell.revealed {return;}

            let neighbors = cell.get_neighbors(self);
            if !neighbors.iter().filter(|c| c.bomb && c.flag).count() == cell.number as usize {return;}

            neighbors.iter().filter(|c| !c.bomb && !c.revealed).for_each(|c| {
                self.reveal(c.row, c.col);
            });
                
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
            let mut bombs = Game::choose_random(&mut grid, bombs);
            bombs.iter_mut().for_each(|c| {c.bomb = true;});

            grid
        }

        fn choose_random<T>(grid: &mut [Vec<T>], x: usize) -> Vec<&mut T> {
            grid.iter_mut()
            .flatten()
            .sample(&mut rand::rng(), x)
        }

        
    }
}