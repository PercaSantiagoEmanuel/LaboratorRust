mod global;
mod start_menu;
mod play_menu;

use global::GameState;
use macroquad::prelude::*;
use std::error::Error;
use std::sync::mpsc;

async fn run() -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut state = GameState::Start;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        clear_background(Color::from_rgba(18, 22, 28, 255));

        match state {
            GameState::Start => start_menu::update_and_draw(&mut state, 0),
            GameState::Playing => play_menu::update_and_draw(&mut state, 0),
            GameState::Options => {},
            GameState::Pause => {},
            GameState::GameOver => {}
        }

        next_frame().await;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (tx, rx) = mpsc::channel();

    macroquad::Window::from_config(start_menu::window_conf(), async move {
        let res = run().await;
        if let Err(err) = tx.send(res) {
            eprintln!("Channel error: {err}");
        }
    });

    rx.recv()?
}
