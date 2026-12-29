pub mod solver {

    use crate::logic::game::minesweeper::{self, Cell, Game};

    #[derive(PartialEq)]
    pub enum Action {
        Flag,
        Dig,
        Nothing
    }

    pub struct Move {
        pub row: usize,
        pub col: usize,
        pub action: Action
    }

    pub fn hint(grid: &Vec<Vec<minesweeper::Cell>>) -> Vec<Move> {
        let height: usize = grid.len();
        let width: usize = grid.first().map_or(0, |row| row.len());
        if width == 0 {
            return Vec::new();
        }

        let bombs: usize = grid.iter().flatten().filter(|c| c.bomb).count();

        let mut game = minesweeper::Game::new(width, height, bombs);
        game.grid = grid.clone();

        let mut moves = Vec::new();

        // We could give a hint based on what the game knows.. or we could give a hint based on solvability.
        let uncovered_cells = grid.iter().flatten().filter(|c| c.revealed && !c.bomb && c.number != 0);

        // check for cells which already have all the flags around them
        flag_count_check(&mut moves, uncovered_cells.clone(), &mut game);

        // check if a cell has the same amount of empty cells as its value
        empty_value_check(&mut moves, uncovered_cells.clone(), &mut game);

        moves
    }

    fn empty_value_check<'a>(
        moves: &mut Vec<Move>,
        uncovered_cells: impl Iterator<Item = &'a Cell>,
        game: &mut Game,
    ) { 

        let mut checked: Vec<(usize, usize)> = Vec::new();
        for cell in uncovered_cells {
            let neighbors = cell.get_neighbors(game);
            let flagged_neighbors = neighbors.iter().filter(|c| c.flag).count();
            let empty_neighbors = neighbors.iter().filter(|c| c.number == 0 && !c.revealed);
            let empty_neighbor_count = empty_neighbors.clone().count();

            // Doesnt count flagged neighbors for some reason!!! FIXXXXXXXX

            if empty_neighbor_count+flagged_neighbors == cell.number as usize {
                // its free to flag if the flags were correct (they probably don't exist)
                for empty_cell in empty_neighbors {
                    if checked.contains(&(empty_cell.row, empty_cell.col)) {continue;}
                    moves.push(Move{
                        row: empty_cell.row,
                        col: empty_cell.col,
                        action: Action::Flag
                    });
                    checked.push((empty_cell.row, empty_cell.col));
                }
            }
        }
    }

    fn flag_count_check<'a>(
        moves: &mut Vec<Move>,
        uncovered_cells: impl Iterator<Item = &'a Cell>,
        game: &mut Game,
    ) {
        let mut checked: Vec<(usize, usize)> = Vec::new();
        for cell in uncovered_cells {
            let neighbors = cell.get_neighbors(game);
            let flagged_neighbors = neighbors.iter().filter(|c| c.flag).count();
            if flagged_neighbors == cell.number as usize {
                let free_cells = neighbors.iter().filter(|c| !c.flag && !c.revealed);

                for cell in free_cells {
                    if checked.contains(&(cell.row, cell.col)) {
                        continue;
                    }
                    moves.push(Move {
                        row: cell.row,
                        col: cell.col,
                        action: Action::Dig
                    });

                    checked.push((cell.row, cell.col));
                    // this should be free as long as the flags were placed correctly.
                }
            }
        }
    }
}