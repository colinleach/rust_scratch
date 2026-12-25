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
    u16::try_from(measurement).ok()
}

pub fn to_signed(measurement: u16) -> i32 {
    i32::from(measurement)
}

impl From<Essence> for Elixir {
    fn from(essence: Essence) -> Self {
        Self {
            strength: u32::from(essence.potency) * 3,
        }
    }
}

impl TryFrom<i32> for Essence {
    type Error = MeasurementError;

    fn try_from(measurement: i32) -> Result<Self, Self::Error> {
        if measurement < 0 {
            return Err(MeasurementError::Negative);
        }
        let potency = to_unsigned(measurement).ok_or(MeasurementError::TooStrong)?;
        Ok(Self { potency })
    }
}

impl FromStr for Essence {
    type Err = MeasurementError;

    fn from_str(label: &str) -> Result<Self, Self::Err> {
        let number = label
            .strip_suffix(" drops")
            .ok_or(MeasurementError::BadLabel)?;
        let measurement: i32 = number.parse().map_err(|_| MeasurementError::BadLabel)?;
        Self::try_from(measurement)
    }
}

impl fmt::Display for Elixir {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "elixir of strength {}", self.strength)
    }
}

pub fn brew(label: &str) -> Result<String, MeasurementError> {
    let essence: Essence = label.parse()?;
    let elixir = Elixir::from(essence);
    Ok(format!("You have brewed an {elixir}."))
}
