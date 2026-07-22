mod framebuffer;
mod render;

use framebuffer::Framebuffer;
use raylib::prelude::*;
use render::{CometShip, DEAD_COLOR, render, seed_comet_ship};

const WINDOW_WIDTH: i32 = 1000;
const WINDOW_HEIGHT: i32 = 700;
const GRID_WIDTH: i32 = 200;
const GRID_HEIGHT: i32 = 140;

fn reset_world(framebuffer: &mut Framebuffer, ship: &mut CometShip) {
    framebuffer.set_background_color(DEAD_COLOR);
    framebuffer.clear();
    seed_comet_ship(framebuffer);
    *ship = CometShip::new();
    ship.draw(framebuffer);
}

fn main() {
    let (mut window, raylib_thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Conway: Nave Cometa | ESPACIO pausa | R reinicia | +/- velocidad")
        .log_level(TraceLogLevel::LOG_WARNING)
        .build();

    window.set_target_fps(60);

    // Cada píxel lógico se muestra como un bloque de 5x5 en la ventana.
    let mut framebuffer = Framebuffer::new(GRID_WIDTH, GRID_HEIGHT);
    let mut ship = CometShip::new();
    reset_world(&mut framebuffer, &mut ship);

    let mut paused = false;
    let mut frames_per_generation: u32 = 4;
    let mut frame_counter = 0_u32;

    while !window.window_should_close() {
        if window.is_key_pressed(KeyboardKey::KEY_SPACE) {
            paused = !paused;
        }
        if window.is_key_pressed(KeyboardKey::KEY_R) {
            reset_world(&mut framebuffer, &mut ship);
            frame_counter = 0;
        }
        if window.is_key_pressed(KeyboardKey::KEY_S) {
            framebuffer.render_to_file("conway.png");
        }
        if window.is_key_pressed(KeyboardKey::KEY_EQUAL)
            || window.is_key_pressed(KeyboardKey::KEY_KP_ADD)
        {
            frames_per_generation = frames_per_generation.saturating_sub(1).max(1);
        }
        if window.is_key_pressed(KeyboardKey::KEY_MINUS)
            || window.is_key_pressed(KeyboardKey::KEY_KP_SUBTRACT)
        {
            frames_per_generation = (frames_per_generation + 1).min(30);
        }

        if !paused {
            frame_counter += 1;
            if frame_counter >= frames_per_generation {
                render(&mut framebuffer);
                ship.advance(&mut framebuffer);
                frame_counter = 0;
            }
        }

        framebuffer.swap_buffers(&mut window, &raylib_thread);
    }
}
