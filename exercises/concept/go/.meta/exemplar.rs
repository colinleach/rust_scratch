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
    let (column, row) = text.split_once(',').ok_or(MoveError::BadFormat)?;
    let column = column.parse::<u32>().map_err(|_| MoveError::NotANumber)?;
    let row = row.parse::<u32>().map_err(|_| MoveError::NotANumber)?;
    Ok(Point { column, row })
}

impl Game {
    pub fn check_on_board(&self, point: &Point) -> Result<(), MoveError> {
        if (1..=self.size).contains(&point.column) && (1..=self.size).contains(&point.row) {
            Ok(())
        } else {
            Err(MoveError::OffTheBoard)
        }
    }

    pub fn check_free(&self, point: &Point) -> Result<(), MoveError> {
        if self.stones.contains(point) {
            Err(MoveError::Occupied)
        } else if self.ko.as_ref() == Some(point) {
            Err(MoveError::Ko)
        } else {
            Ok(())
        }
    }

    pub fn play(&mut self, text: &str) -> Result<(), MoveError> {
        let point = parse_point(text)?;
        self.check_on_board(&point)?;
        self.check_free(&point)?;
        self.stones.push(point);
        self.ko = None;
        Ok(())
    }

    pub fn play_all(&mut self, moves: &[&str]) -> Result<usize, MoveError> {
        for text in moves {
            self.play(text)?;
        }
        Ok(self.stones.len())
    }

    pub fn last_row(&self) -> Option<u32> {
        Some(self.stones.last()?.row)
    }
}
