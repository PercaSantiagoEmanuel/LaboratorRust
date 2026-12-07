#[derive(Clone, Copy, PartialEq)]
pub enum GameState {
    Start,
    Options,
    Playing,
    Pause,
    GameOver,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Coordinates {
    pub x: i32,
    pub y: i32,
}

pub const GRID_WIDTH: i32 = 15;
pub const GRID_HEIGHT: i32 = 17;

pub const CELL_SIZE: f32 = 25.0;
pub const TOP_BAR: f32 = 50.0;
