#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub column: u32,
    pub row: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MoveError {
    BadFormat,
    NotANumber,
    OffTheBoard,
    Occupied,
    Ko,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    pub size: u32,
    pub stones: Vec<Point>,
    pub ko: Option<Point>,
}

pub fn parse_point(text: &str) -> Result<Point, MoveError> {
    todo!("return the point in {text:?}")
}

impl Game {
    pub fn check_on_board(&self, point: &Point) -> Result<(), MoveError> {
        todo!("is {point:?} on the board?")
    }

    pub fn check_free(&self, point: &Point) -> Result<(), MoveError> {
        todo!("may a stone be placed on {point:?}?")
    }

    pub fn play(&mut self, text: &str) -> Result<(), MoveError> {
        todo!("play the move {text:?}")
    }

    pub fn play_all(&mut self, moves: &[&str]) -> Result<usize, MoveError> {
        todo!("play the moves {moves:?}")
    }

    pub fn last_row(&self) -> Option<u32> {
        todo!("return the row of the last stone")
    }
}
