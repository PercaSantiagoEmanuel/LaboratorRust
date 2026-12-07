use crate::global::*;
use macroquad::prelude::*;

pub fn window_conf() -> Conf {
    Conf {
        window_title: "Project Snake".to_owned(),
        fullscreen: true,
        window_resizable: false,
        ..Default::default()
    }
}

pub fn update_and_draw(state: &mut GameState, high_score: u32) {
    clear_background(Color::from_rgba(18, 22, 32, 255));

    // Background lines
    let step: f32 = 40.0;
    let line_color = Color::from_rgba(255, 255, 255, 15);

    // x coordinate line: "  |  "
    let mut x: f32 = 0.0;
    while x < screen_width() {
        draw_line(x, 0.0, x, screen_height(), 1.0, line_color);
        x += step;
    }

    // y coordinate line: "  -  "

    let mut y: f32 = 0.0;
    while y <= screen_height() {
        draw_line(0.0, y, screen_width(), y, 1.0, line_color);
        y += step;
    }

    // Title
    let text = "Snake";
    let font_size: u16 = 160;
    let text_width = measure_text(text, None, font_size, 1.0).width;

    draw_text(
        text,
        text_width / 2.0,
        screen_height() * 0.25,
        f32::from(font_size),
        BLUE,
    );
}
