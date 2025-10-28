use raylib::prelude::*;
use std::ops::Range;

pub struct Grid {
    pub rows: usize,
    pub columns: usize,
    cell_size: usize,
    cells: Vec<Vec<CellState>>,
}

#[derive(Clone, Copy)]
pub enum CellState {
    DEAD = 0,
    ALIVE = 1,
}

impl Grid {
    pub fn new(width: usize, height: usize, cell_size: usize) -> Self {
        let rows = height / cell_size;
        let columns = width / cell_size;
        let cells = vec![vec![CellState::DEAD; columns]; rows];
        Self {
            rows,
            columns,
            cell_size,
            cells,
        }
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle) {
        for row_idx in 0..self.rows {
            for col_idx in 0..self.columns {
                let cell = &self.cells[row_idx][col_idx];
                let color = match cell {
                    CellState::DEAD => Color {
                        r: 55,
                        g: 55,
                        b: 55,
                        a: 255,
                    },
                    CellState::ALIVE => Color {
                        r: 0,
                        g: 255,
                        b: 0,
                        a: 255,
                    },
                };

                let x = (col_idx * self.cell_size) as i32;
                let y = (row_idx * self.cell_size) as i32;

                d.draw_rectangle(x, y, self.cell_size as i32, self.cell_size as i32, color);
            }
        }
    }

    pub fn set_value(&mut self, row: usize, column: usize, cell_state: CellState) {
        if let Some(row_ref) = self.cells.get_mut(row) {
            if let Some(cell_ref) = row_ref.get_mut(column) {
                *cell_ref = cell_state;
            }
        }
    }

    pub fn get_value(&self, row: usize, column: usize) -> CellState {
        self.cells
            .get(row)
            .and_then(|r| r.get(column))
            .copied()
            .unwrap_or(CellState::DEAD)
    }

    pub fn fill_random(&mut self, d: &mut RaylibHandle) {
        for row in self.cells.iter_mut() {
            for cell in row.iter_mut() {
                let r: i32 = d.get_random_value(0..2); 
                *cell = if r == 0 {
                    CellState::DEAD
                } else {
                    CellState::ALIVE
                };
            }
        }
    }

    pub fn toggle_cel(&mut self, row: usize, column: usize) {
        match self.get_value(row, column) {
            CellState::DEAD => self.set_value(row, column, CellState::ALIVE),
            CellState::ALIVE => self.set_value(row, column, CellState::DEAD),
        }
    }

    pub fn clear(&mut self) {
        for row in &mut self.cells {
            for cell in row {
                *cell = CellState::DEAD
            }
        }
    }
}
