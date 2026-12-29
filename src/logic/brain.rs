pub mod solver {

    use std::collections::HashSet;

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
        
        
        let revealed_cells = grid.iter().flatten().filter(|c| c.revealed && c.number != 0);
        let mut uncovered_cells: Vec<UncoveredCell> = Vec::new();
        for cell in revealed_cells {
            let neighbors = cell.get_neighbors(&mut game);
            let flagged_neighbors = neighbors.iter().filter(|c| c.flag).count();
            uncovered_cells.push(UncoveredCell{
                cell, neighbors, flagged_neighbors
            });
        }
        
        let mut checked: HashSet<(usize, usize)> = HashSet::new();
        for cell in uncovered_cells {
            // check for cells which already have all the flags around them
            dig_forced_cells(&mut moves, &cell, &mut checked);
            // check if a cell has the same amount of empty cells as its value
            flag_forced_cells(&mut moves, &cell, &mut checked);
        }
        moves
    }

    pub struct UncoveredCell<'a> {
        cell: &'a Cell,
        neighbors: Vec<Cell>,
        flagged_neighbors: usize
    }

    fn flag_forced_cells(
        moves: &mut Vec<Move>,
        cell: &UncoveredCell,
        checked: &mut HashSet<(usize, usize)>
    ) { 

        let hidden_neighbors: Vec<&Cell> = cell.neighbors.iter().filter(|c| !c.revealed && !c.flag).collect();

        if hidden_neighbors.len()+cell.flagged_neighbors == cell.cell.number as usize {
            // its free to flag if the flags were correct
            for empty_cell in hidden_neighbors {
                if !checked.insert((empty_cell.row, empty_cell.col)) {continue;}
                moves.push(Move{
                    row: empty_cell.row,
                    col: empty_cell.col,
                    action: Action::Flag
                });
            }
        }
        
    }

    fn dig_forced_cells(
        moves: &mut Vec<Move>,
        cell: &UncoveredCell,
        checked: &mut HashSet<(usize,usize)>
    ) {
        
        if cell.flagged_neighbors == cell.cell.number as usize {
            let free_cells = cell.neighbors.iter().filter(|c| !c.flag && !c.revealed);
            for cell in free_cells {
                if !checked.insert((cell.row, cell.col)) {continue;}
                moves.push(Move {
                    row: cell.row,
                    col: cell.col,
                    action: Action::Dig
                });
            }
        }
        
    }
}