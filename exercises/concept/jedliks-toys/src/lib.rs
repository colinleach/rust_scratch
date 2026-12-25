#[derive(Debug)]
pub struct Car {
    // TODO: add the fields that a car needs
}

impl Car {
    pub fn new(speed: u32, battery_drain: u32) -> Self {
        todo!("return a car with speed {speed} and battery drain {battery_drain}")
    }

    pub fn display_distance(&self) -> String {
        todo!("show the distance that the car has driven")
    }

    pub fn display_battery(&self) -> String {
        todo!("show the charge of the battery")
    }

    pub fn drive(&mut self) {
        todo!("drive the car")
    }

    pub fn can_finish(&self, track_distance: u32) -> bool {
        todo!("can the car drive {track_distance} meters?")
    }

    pub fn nitro() -> Self {
        todo!("return a new nitro car")
    }

    pub fn change_battery(self) -> Self {
        todo!("return the car with a full battery")
    }
}
