use crate::global::*;
use macroquad::prelude::*;

pub fn window_conf() -> Conf {
    Conf {
        window_title: "Project Snake".to_owned(),
        fullscreen: true,
        window_resizable: false,
        high_dpi: true,
        ..Default::default()
    }
}

pub fn update_and_draw(state: &mut GameState, high_score: u32) {
    clear_background(Color::from_rgba(14, 17, 26, 255));
    let scale = screen_height() / 1080.0;
    let angle = (-5.0_f32).to_radians();

    // Background grid
    let step: f32 = 40.0 * scale;
    let line_color = Color::from_rgba(255, 255, 255, 14);
    let mut x: f32 = 0.0;
    while x < screen_width() {
        draw_line(x, 0.0, x, screen_height(), 1.0, line_color);
        x += step;
    }
    let mut y: f32 = 0.0;
    while y <= screen_height() {
        draw_line(0.0, y, screen_width(), y, 1.0, line_color);
        y += step;
    }

    // Snake title with shadow
    let title = "SNAKE";
    let title_size = (170.0 * scale) as u16;
    let title_w = measure_text(title, None, title_size, 1.0).width;
    let title_x = (screen_width() - title_w) / 2.0;
    let title_y = screen_height() * 0.22;

    // Title shadow
    draw_text_ex(
        title,
        title_x + 8.0 * scale,
        title_y + 8.0 * scale,
        TextParams {
            font_size: title_size,
            color: Color::from_rgba(0, 90, 60, 255),
            rotation: angle,
            ..Default::default()
        },
    );
    // Title
    draw_text_ex(
        title,
        title_x,
        title_y,
        TextParams {
            font_size: title_size,
            color: Color::from_rgba(50, 255, 150, 255),
            rotation: angle,
            ..Default::default()
        },
    );

    // Snake decoration
    let sq = 26.0 * scale;
    let snake_x = (screen_width() - sq * 7.0) / 2.0;
    let snake_y = screen_height() * 0.26;
    for i in 0..5 {
        draw_rectangle(
            snake_x + i as f32 * (sq + 6.0 * scale),
            snake_y,
            sq,
            sq,
            Color::from_rgba(50, 255, 150, 120 + i as u8 * 30),
        );
    }
    // Apple
    draw_rectangle(
        snake_x + 6.0 * (sq + 6.0 * scale),
        snake_y,
        sq,
        sq,
        Color::from_rgba(255, 65, 85, 255),
    );

    // Highscore
    let hs_text = format!("HIGHSCORE: {}", high_score);
    let hs_size = (46.0 * scale) as u16;
    let hs_w = measure_text(&hs_text, None, hs_size, 1.0).width;
    draw_text(
        &hs_text,
        (screen_width() - hs_w) / 2.0,
        screen_height() * 0.35,
        f32::from(hs_size),
        SKYBLUE,
    );

    // PLAY, OPTIONS, QUIT
    let btn_w = 460.0 * scale;
    let btn_h = 85.0 * scale;
    let btn_x = (screen_width() - btn_w) / 2.0;

    let buttons = [
        ("PLAY", Color::from_rgba(35, 190, 115, 255), Color::from_rgba(60, 255, 160, 255)),
        ("OPTIONS", Color::from_rgba(35, 115, 215, 255), Color::from_rgba(0, 195, 255, 255)),
        ("QUIT", Color::from_rgba(195, 45, 60, 255), Color::from_rgba(255, 75, 95, 255)),
    ];

    for (i, (label, base_color, hover_color)) in buttons.iter().enumerate() {
        let btn_y = screen_height() * 0.44 + i as f32 * (btn_h + 28.0 * scale);
        let hovered = Rect::new(btn_x, btn_y - 15.0 * scale, btn_w, btn_h)
            .contains(mouse_position().into());
        let shift = if hovered { -14.0 * scale } else { 0.0 };

        // Shadow
        draw_rectangle_ex(
            btn_x + shift - 8.0 * scale,
            btn_y + 8.0 * scale,
            btn_w,
            btn_h,
            DrawRectangleParams {
                offset: vec2(0.0, 0.0),
                rotation: angle,
                color: BLACK,
            },
        );

        // Buton
        draw_rectangle_ex(
            btn_x + shift,
            btn_y,
            btn_w,
            btn_h,
            DrawRectangleParams {
                offset: vec2(0.0, 0.0),
                rotation: angle,
                color: if hovered { *hover_color } else { *base_color },
            },
        );

        // Centered text
        let text_size = (60.0 * scale) as u16;
        let text_w = measure_text(label, None, text_size, 1.0).width;
        draw_text_ex(
            label,
            btn_x + shift + (btn_w - text_w) / 2.0,
            btn_y + btn_h * 0.56,
            TextParams {
                font_size: text_size,
                color: if hovered { BLACK } else { WHITE },
                rotation: angle,
                ..Default::default()
            },
        );

        // Click
        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            match *label {
                "PLAY" => *state = GameState::Playing,
                "OPTIONS" => *state = GameState::Options,
                "QUIT" => std::process::exit(0),
                _ => {}
            }
        }
    }
}