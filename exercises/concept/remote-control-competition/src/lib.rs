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
        todo!("drive the production car")
    }

    fn distance(&self) -> u32 {
        todo!("return the distance")
    }

    fn name(&self) -> String {
        todo!("return the name")
    }
}

impl RemoteControlCar for ExperimentalCar {
    fn drive(&mut self) {
        todo!("drive the experimental car")
    }

    fn distance(&self) -> u32 {
        todo!("return the distance")
    }

    fn name(&self) -> String {
        todo!("return the name")
    }
}

pub fn test_drive(car: &mut dyn RemoteControlCar) -> u32 {
    todo!("drive the {} once", car.name())
}

pub fn build_car(order: &str) -> Option<Box<dyn RemoteControlCar>> {
    todo!("build a car for the order {order:?}")
}

pub fn race(cars: &mut [Box<dyn RemoteControlCar>], rounds: u32) {
    todo!("let {} cars drive {rounds} rounds", cars.len())
}

pub fn leader(cars: &[Box<dyn RemoteControlCar>]) -> Option<String> {
    todo!("find the leader of {} cars", cars.len())
}
