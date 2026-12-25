use remote_control_competition::*;

struct BrokenCar;

impl RemoteControlCar for BrokenCar {
    fn drive(&mut self) {}

    fn distance(&self) -> u32 {
        15
    }

    fn name(&self) -> String {
        "broken car".to_string()
    }
}

fn cars() -> Vec<Box<dyn RemoteControlCar>> {
    vec![
        Box::new(ProductionCar { distance: 0 }),
        Box::new(BrokenCar),
        Box::new(ExperimentalCar {
            number: 7,
            distance: 0,
        }),
    ]
}

#[test]
fn task_1_name_of_a_production_car() {
    assert_eq!(ProductionCar { distance: 0 }.name(), "production car");
}

#[test]
#[ignore]
fn task_1_name_of_an_experimental_car() {
    assert_eq!(
        ExperimentalCar {
            number: 3,
            distance: 0
        }
        .name(),
        "experimental car 3"
    );
}

#[test]
#[ignore]
fn task_1_drive_a_production_car() {
    let mut car = ProductionCar { distance: 0 };
    car.drive();
    assert_eq!(car.distance(), 10);
    car.drive();
    assert_eq!(car.distance(), 20);
}

#[test]
#[ignore]
fn task_1_drive_an_experimental_car() {
    let mut car = ExperimentalCar {
        number: 3,
        distance: 100,
    };
    car.drive();
    assert_eq!(car.distance(), 120);
}

#[test]
#[ignore]
fn task_2_test_drive_with_a_broken_car() {
    assert_eq!(test_drive(&mut BrokenCar), 0);
}

#[test]
#[ignore]
fn task_2_test_drive() {
    let mut car = ProductionCar { distance: 50 };
    assert_eq!(test_drive(&mut car), 10);
    assert_eq!(car.distance, 60);
    let mut car = ExperimentalCar {
        number: 3,
        distance: 0,
    };
    assert_eq!(test_drive(&mut car), 20);
    assert_eq!(car.distance, 20);
}

#[test]
#[ignore]
fn task_3_unknown_order() {
    assert!(build_car("submarine").is_none());
}

#[test]
#[ignore]
fn task_3_build_cars() {
    let car = build_car("production").unwrap();
    assert_eq!(car.name(), "production car");
    assert_eq!(car.distance(), 0);
    let car = build_car("experimental").unwrap();
    assert_eq!(car.name(), "experimental car 1");
    assert_eq!(car.distance(), 0);
}

#[test]
#[ignore]
fn task_4_race() {
    let mut cars = cars();
    race(&mut cars, 3);
    assert_eq!(cars[0].distance(), 30);
    assert_eq!(cars[1].distance(), 15);
    assert_eq!(cars[2].distance(), 60);
}

#[test]
#[ignore]
fn task_4_race_without_rounds() {
    let mut cars = cars();
    race(&mut cars, 0);
    assert_eq!(cars[0].distance(), 0);
}

#[test]
#[ignore]
fn task_5_leader_before_the_race() {
    assert_eq!(leader(&cars()), Some("broken car".to_string()));
}

#[test]
#[ignore]
fn task_5_leader_without_cars() {
    assert_eq!(leader(&[]), None);
}

#[test]
#[ignore]
fn task_5_leader_after_the_race() {
    let mut cars = cars();
    for car in &mut cars {
        car.drive();
    }
    assert_eq!(leader(&cars), Some("experimental car 7".to_string()));
}

#[test]
#[ignore]
fn task_5_leader_with_a_tie() {
    let cars: Vec<Box<dyn RemoteControlCar>> = vec![
        Box::new(ExperimentalCar {
            number: 1,
            distance: 40,
        }),
        Box::new(ProductionCar { distance: 40 }),
    ];
    assert_eq!(leader(&cars), Some("experimental car 1".to_string()));
}
