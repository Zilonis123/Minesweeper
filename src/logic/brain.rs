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
            let neighbors = cell.get_neighbors(&game);
            let flagged_neighbors = neighbors.iter().filter(|c| c.flag).count();

            let hidden_neighbors: Vec<(usize, usize)> = neighbors
            .iter()
            .filter(|c| !c.revealed && !c.flag)
            .map(|c| (c.row, c.col))
            .collect();

            uncovered_cells.push(UncoveredCell{
                cell, neighbors, flagged_neighbors, hidden_neighbors
            });
        }
        
        let mut checked: HashSet<(usize, usize)> = HashSet::new();
        for cell in uncovered_cells {

            subset_rule(&mut moves, &cell, &game);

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
        flagged_neighbors: usize,
        hidden_neighbors: Vec<(usize, usize)>
    }

    fn subset_rule(
        moves: &mut Vec<Move>,
        cell: &UncoveredCell,
        game: &Game
    ) {
        /*
        get 2 neighbors (A,B)
        if one contains ALL of the others hidden neighbors (A contains B)
        then two rules apply
        1. A's remaining bombs - B's remaining bombs = x
        A's extra cells contain X bombs and if X == 0 then you can dig them up
         */

        // finds the situation that above specifies
        let mut b: Option<&Cell> = None;
        cell.neighbors
        .iter()
        .filter(|c| c.revealed && c.number != 0)
        .for_each(|c1| {
            if c1.get_neighbors(&game).iter()
            .filter(|c| !c.revealed && !c.flag)
            .all(|c1| cell.hidden_neighbors.contains(&(c1.row, c1.col))) {
                b = Some(c1);
            }
        
        });

        if let Some(b_cell) = b {

            let b_neighbors = b_cell.get_neighbors(game);
            let b_bombs = b_neighbors.iter().filter(|c| c.bomb && !c.flag).count();
            let a_bombs = cell.cell.number as usize-cell.flagged_neighbors;

            let a_extra_cells: Vec<&Cell> = cell.neighbors.iter().filter(|c| !b_neighbors.contains(c) && !c.revealed && !c.flag).collect();
            if a_bombs-b_bombs == 0 {
                for c in a_extra_cells {
                    moves.push(Move { row: c.row, col: c.col, action: Action::Dig });
                }
            } else if a_bombs-b_bombs == a_extra_cells.len() {
                for c in a_extra_cells {
                    moves.push(Move { row: c.row, col: c.col, action: Action::Flag });
                }
            }

        }
        
         
    }

    fn flag_forced_cells(
        moves: &mut Vec<Move>,
        cell: &UncoveredCell,
        checked: &mut HashSet<(usize, usize)>
    ) { 


        if cell.hidden_neighbors.len()+cell.flagged_neighbors == cell.cell.number as usize {
            // its free to flag if the flags were correct
            cell.hidden_neighbors.iter().for_each(|(row, col)| {
                if checked.insert((*row, *col)) {
                        moves.push(Move{
                        row: *row,
                        col: *col,
                        action: Action::Flag
                    });
                }
            });
        }
        
    }

    fn dig_forced_cells(
        moves: &mut Vec<Move>,
        cell: &UncoveredCell,
        checked: &mut HashSet<(usize,usize)>
    ) {
        
        if cell.flagged_neighbors == cell.cell.number as usize {
            cell.hidden_neighbors.iter().for_each(|(row, col)| {
                if checked.insert((*row, *col)) {
                    moves.push(Move {
                        row: *row,
                        col: *col,
                        action: Action::Dig}
                    );
                }
            });
                
        }
        
    }
}