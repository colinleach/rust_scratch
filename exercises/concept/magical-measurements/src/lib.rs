use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Essence {
    pub potency: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Elixir {
    pub strength: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MeasurementError {
    Negative,
    TooStrong,
    BadLabel,
}

pub fn to_unsigned(measurement: i32) -> Option<u16> {
    todo!("convert {measurement} to an unsigned number")
}

pub fn to_signed(measurement: u16) -> i32 {
    todo!("convert {measurement} to a signed number")
}

impl From<Essence> for Elixir {
    fn from(essence: Essence) -> Self {
        todo!("turn {essence:?} into an elixir")
    }
}

impl TryFrom<i32> for Essence {
    type Error = MeasurementError;

    fn try_from(measurement: i32) -> Result<Self, Self::Error> {
        todo!("turn {measurement} into an essence")
    }
}

impl FromStr for Essence {
    type Err = MeasurementError;

    fn from_str(label: &str) -> Result<Self, Self::Err> {
        todo!("read the label {label:?}")
    }
}

impl fmt::Display for Elixir {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // `{:p}` is there only to use the parameter `f`.
        todo!("write {self:?} into {:p}", f)
    }
}

pub fn brew(label: &str) -> Result<String, MeasurementError> {
    todo!("brew an elixir from an essence with the label {label:?}")
}
