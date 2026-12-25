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
            todo!("build a red motor with a power of {power}")
        }

        pub fn power(&self) -> u32 {
            todo!("return the power of {self:?}")
        }
    }

    pub mod telemetry {
        pub fn report(motor: &super::Motor) -> String {
            todo!("write a report about {motor:?}")
        }
    }
}

pub mod blue {
    #[derive(Debug, PartialEq)]
    pub struct Motor {
        cells: u32,
    }

    impl Motor {
        pub fn new(cells: u32) -> Self {
            todo!("build a blue motor with {cells} cells")
        }

        pub fn power(&self) -> u32 {
            todo!("return the power of {self:?}")
        }
    }

    pub mod telemetry {
        pub fn report(motor: &super::Motor) -> String {
            todo!("write a report about {motor:?}")
        }
    }
}

pub fn winner(red: &red::Motor, blue: &blue::Motor) -> Option<Team> {
    todo!("choose between {red:?} and {blue:?}")
}

// TODO: write the module `referee`, with a public function `announce`

pub fn announce_race(red: &red::Motor, blue: &blue::Motor) -> String {
    todo!("announce the result of {red:?} against {blue:?}")
}
