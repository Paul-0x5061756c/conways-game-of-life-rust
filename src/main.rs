use crate::simulation::Simulation;
use raylib::prelude::*;

mod grid;
mod simulation;

const GREY: Color = Color::new(29, 29, 29, 255);
const WINDOW_WIDTH: i32 = 750;
const WINDOW_HEIGHT: i32 = 750;
const CELL_SIZE: u32 = 25;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Conway's Game Of Life")
        .build();

    let mut fps = 12;
    rl.set_target_fps(fps);

    let mut simulation = Simulation::new(
        WINDOW_WIDTH as usize,
        WINDOW_HEIGHT as usize,
        CELL_SIZE as usize,
    );
    while !rl.window_should_close() {
        if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
            let mouse_pos = rl.get_mouse_position();
            let row = mouse_pos.y as u32 / CELL_SIZE;
            let column = mouse_pos.x as u32 / CELL_SIZE;
            simulation.toggle_cel(row as usize, column as usize);
        }

        if rl.is_key_pressed(KeyboardKey::KEY_ENTER) {
            simulation.toggle_running();
            rl.set_window_title(
                &thread,
                &format!(
                    "Conway's Game Of Life - {}",
                    if simulation.run { "Running" } else { "Paused" }
                ),
            );
        }

        if rl.is_key_pressed(KeyboardKey::KEY_F) {
            fps += 2;
            rl.set_target_fps(fps);
        }

        if rl.is_key_pressed(KeyboardKey::KEY_S) {
            if fps > 5 {
                fps -= 2;
                rl.set_target_fps(fps);
            }
        }

        let pressed_r = rl.is_key_pressed(KeyboardKey::KEY_R);
        let pressed_c = rl.is_key_pressed(KeyboardKey::KEY_C);

        simulation.update();

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(GREY);

        if pressed_r {
            simulation.clear_random_state(&mut d);
        }

        if pressed_c {
            simulation.clear_grid();
        }

        simulation.draw(&mut d);
    }
}
