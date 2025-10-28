use std::mem;

use raylib::prelude::RaylibDrawHandle;

use crate::grid::{CellState, Grid};


pub struct Simulation{
    grid: Grid,
    temp_grid: Grid,
    pub run: bool,
}

impl Simulation {
    pub fn new(width: usize, height: usize, cell_size: usize) -> Self {
        let g = Grid::new(width, height, cell_size);
        let temp_g = Grid::new(width, height, cell_size);
        Self {
            run: false,
            grid: g,
            temp_grid: temp_g,
        }
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle){
        self.grid.draw(d);
    }
    pub fn count_live_neighbours(&self, row: usize, column: usize) -> usize{
        let mut live_neighbours = 0;

        let neighbour_vectors: Vec<(isize, isize)> = vec![
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (-1, 1),
            (1, -1),
            (1, 1)
        ];

        for (dr, dc) in neighbour_vectors  {
            let r = ((row as isize + dr + self.grid.rows as isize) % self.grid.rows as isize) as usize;
            let c = ((column as isize + dc + self.grid.columns as isize) % self.grid.columns as isize) as usize;

            let cs = self.grid.get_value(r, c);

            match cs {
                CellState::ALIVE => live_neighbours += 1,
                CellState::DEAD => {} 
            }
        }
        live_neighbours
    }

    pub fn update(&mut self) {
        if self.run {
            for row in 0..self.grid.rows {
                for column in 0..self.grid.columns {
                    let live_neighbours = self.count_live_neighbours(row, column);
                    let cell_value = self.grid.get_value(row, column);

                    let new_state = match (cell_value, live_neighbours) {
                        (CellState::ALIVE, 2 | 3) => CellState::ALIVE,
                        (CellState::DEAD, 3) => CellState::ALIVE,
                        _ => CellState::DEAD,
                    };

                    self.temp_grid.set_value(row, column, new_state);
                }
            }
            mem::swap(&mut self.grid, &mut self.temp_grid);
        }
    }

    pub fn toggle_running(&mut self){
        self.run = !self.run;
    }

    pub fn clear_grid(&mut self){
        if !self.run
        {
            self.grid.clear();
        }

    }
    pub fn clear_random_state(&mut self, d: &mut RaylibDrawHandle){
        if !self.run
        {
            self.grid.fill_random(d);
        }

    }
    pub fn toggle_cel(&mut self, row: usize, column: usize){

        if !self.run
        {
            self.grid.toggle_cel(row, column);
        }
    }
}
