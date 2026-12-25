#[derive(Debug)]
pub struct Car {
    speed: u32,
    battery_drain: u32,
    battery: u32,
    distance: u32,
}

impl Car {
    pub fn new(speed: u32, battery_drain: u32) -> Self {
        Self {
            speed,
            battery_drain,
            battery: 100,
            distance: 0,
        }
    }

    pub fn display_distance(&self) -> String {
        format!("Driven {} meters", self.distance)
    }

    pub fn display_battery(&self) -> String {
        format!("Battery at {}%", self.battery)
    }

    pub fn drive(&mut self) {
        if self.battery >= self.battery_drain {
            self.battery -= self.battery_drain;
            self.distance += self.speed;
        }
    }

    pub fn can_finish(&self, track_distance: u32) -> bool {
        self.battery / self.battery_drain * self.speed >= track_distance
    }

    pub fn nitro() -> Self {
        Self::new(50, 4)
    }

    pub fn change_battery(self) -> Self {
        Self {
            battery: 100,
            ..self
        }
    }
}
