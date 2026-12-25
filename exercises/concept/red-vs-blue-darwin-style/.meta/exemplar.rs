#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Team {
    Red,
    Blue,
}

pub mod red {
    #[derive(Debug, PartialEq)]
    pub struct Motor {
        power: u32,
    }

    impl Motor {
        pub fn new(power: u32) -> Self {
            Self {
                power: power.min(100),
            }
        }

        pub fn power(&self) -> u32 {
            self.power
        }
    }

    pub mod telemetry {
        pub fn report(motor: &super::Motor) -> String {
            format!("red motor: {}", motor.power())
        }
    }
}

pub mod blue {
    #[derive(Debug, PartialEq)]
    pub struct Motor {
        cells: u32,
    }

    const POWER_OF_CELL: u32 = 15;

    impl Motor {
        pub fn new(cells: u32) -> Self {
            Self { cells }
        }

        pub fn power(&self) -> u32 {
            self.cells * POWER_OF_CELL
        }
    }

    pub mod telemetry {
        pub fn report(motor: &super::Motor) -> String {
            format!("blue motor: {} from {} cells", motor.power(), motor.cells)
        }
    }
}

mod referee {
    use crate::Team;

    pub fn announce(winner: Option<Team>) -> String {
        let text = match winner {
            Some(Team::Red) => "Red wins!",
            Some(Team::Blue) => "Blue wins!",
            None => "It is a draw.",
        };
        text.to_string()
    }
}

pub fn winner(red: &red::Motor, blue: &blue::Motor) -> Option<Team> {
    if red.power() > blue.power() {
        Some(Team::Red)
    } else if blue.power() > red.power() {
        Some(Team::Blue)
    } else {
        None
    }
}

pub fn announce_race(red: &red::Motor, blue: &blue::Motor) -> String {
    referee::announce(winner(red, blue))
}
