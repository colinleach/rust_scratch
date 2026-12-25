use jedliks_toys::*;

#[test]
fn task_1_distance_of_a_new_car() {
    assert_eq!(Car::new(5, 2).display_distance(), "Driven 0 meters");
}

#[test]
#[ignore]
fn task_1_battery_of_a_new_car() {
    assert_eq!(Car::new(5, 2).display_battery(), "Battery at 100%");
}

#[test]
#[ignore]
fn task_2_drive_once() {
    let mut car = Car::new(5, 2);
    car.drive();
    assert_eq!(car.display_distance(), "Driven 5 meters");
    assert_eq!(car.display_battery(), "Battery at 98%");
}

#[test]
#[ignore]
fn task_2_drive_several_times() {
    let mut car = Car::new(8, 11);
    for _ in 0..4 {
        car.drive();
    }
    assert_eq!(car.display_distance(), "Driven 32 meters");
    assert_eq!(car.display_battery(), "Battery at 56%");
}

#[test]
#[ignore]
fn task_2_drive_until_the_battery_is_empty() {
    let mut car = Car::new(9, 50);
    for _ in 0..3 {
        car.drive();
    }
    assert_eq!(car.display_distance(), "Driven 18 meters");
    assert_eq!(car.display_battery(), "Battery at 0%");
}

#[test]
#[ignore]
fn task_2_do_not_drive_with_a_low_battery() {
    let mut car = Car::new(9, 40);
    for _ in 0..3 {
        car.drive();
    }
    assert_eq!(car.display_distance(), "Driven 18 meters");
    assert_eq!(car.display_battery(), "Battery at 20%");
}

#[test]
#[ignore]
fn task_3_finish_with_ease() {
    assert!(Car::new(5, 2).can_finish(100));
}

#[test]
#[ignore]
fn task_3_finish_just_so() {
    assert!(Car::new(5, 2).can_finish(250));
}

#[test]
#[ignore]
fn task_3_not_finish() {
    assert!(!Car::new(5, 2).can_finish(251));
}

#[test]
#[ignore]
fn task_3_not_finish_with_a_part_of_the_battery_left() {
    assert!(!Car::new(10, 30).can_finish(33));
}

#[test]
#[ignore]
fn task_3_not_finish_after_driving() {
    let mut car = Car::new(10, 25);
    assert!(car.can_finish(40));
    car.drive();
    assert!(!car.can_finish(40));
    assert!(car.can_finish(30));
}

#[test]
#[ignore]
fn task_4_drive_a_nitro_car() {
    let mut car = Car::nitro();
    assert_eq!(car.display_battery(), "Battery at 100%");
    car.drive();
    assert_eq!(car.display_distance(), "Driven 50 meters");
    assert_eq!(car.display_battery(), "Battery at 96%");
}

#[test]
#[ignore]
fn task_5_change_the_battery() {
    let mut car = Car::new(9, 40);
    car.drive();
    car.drive();
    let mut car = car.change_battery();
    assert_eq!(car.display_distance(), "Driven 18 meters");
    assert_eq!(car.display_battery(), "Battery at 100%");
    car.drive();
    assert_eq!(car.display_distance(), "Driven 27 meters");
    assert_eq!(car.display_battery(), "Battery at 60%");
}
