pub trait RemoteControlCar {
    fn drive(&mut self);

    fn distance(&self) -> u32;

    fn name(&self) -> String;
}

pub struct ProductionCar {
    pub distance: u32,
}

pub struct ExperimentalCar {
    pub number: u32,
    pub distance: u32,
}

impl RemoteControlCar for ProductionCar {
    fn drive(&mut self) {
        self.distance += 10;
    }

    fn distance(&self) -> u32 {
        self.distance
    }

    fn name(&self) -> String {
        "production car".to_string()
    }
}

impl RemoteControlCar for ExperimentalCar {
    fn drive(&mut self) {
        self.distance += 20;
    }

    fn distance(&self) -> u32 {
        self.distance
    }

    fn name(&self) -> String {
        format!("experimental car {}", self.number)
    }
}

pub fn test_drive(car: &mut dyn RemoteControlCar) -> u32 {
    let before = car.distance();
    car.drive();
    car.distance() - before
}

pub fn build_car(order: &str) -> Option<Box<dyn RemoteControlCar>> {
    match order {
        "production" => Some(Box::new(ProductionCar { distance: 0 })),
        "experimental" => Some(Box::new(ExperimentalCar {
            number: 1,
            distance: 0,
        })),
        _ => None,
    }
}

pub fn race(cars: &mut [Box<dyn RemoteControlCar>], rounds: u32) {
    for car in cars {
        for _ in 0..rounds {
            car.drive();
        }
    }
}

pub fn leader(cars: &[Box<dyn RemoteControlCar>]) -> Option<String> {
    if cars.is_empty() {
        return None;
    }
    let mut leader = &cars[0];
    for car in cars {
        if car.distance() > leader.distance() {
            leader = car;
        }
    }
    Some(leader.name())
}
