use red_vs_blue_darwin_style::*;

#[test]
fn task_1_red_motor() {
    assert_eq!(red::Motor::new(80).power(), 80);
}

#[test]
#[ignore]
fn task_1_red_motor_with_the_largest_power() {
    assert_eq!(red::Motor::new(100).power(), 100);
}

#[test]
#[ignore]
fn task_1_red_motor_with_too_much_power() {
    assert_eq!(red::Motor::new(5000).power(), 100);
}

#[test]
#[ignore]
fn task_2_blue_motor() {
    assert_eq!(blue::Motor::new(4).power(), 60);
}

#[test]
#[ignore]
fn task_2_blue_motor_with_many_cells() {
    assert_eq!(blue::Motor::new(10).power(), 150);
}

#[test]
#[ignore]
fn task_2_blue_motor_without_cells() {
    assert_eq!(blue::Motor::new(0).power(), 0);
}

#[test]
#[ignore]
fn task_3_red_report() {
    assert_eq!(
        red::telemetry::report(&red::Motor::new(80)),
        "red motor: 80"
    );
}

#[test]
#[ignore]
fn task_3_red_report_with_too_much_power() {
    assert_eq!(
        red::telemetry::report(&red::Motor::new(120)),
        "red motor: 100"
    );
}

#[test]
#[ignore]
fn task_3_blue_report() {
    assert_eq!(
        blue::telemetry::report(&blue::Motor::new(4)),
        "blue motor: 60 from 4 cells"
    );
}

#[test]
#[ignore]
fn task_4_red_is_stronger() {
    assert_eq!(
        winner(&red::Motor::new(80), &blue::Motor::new(4)),
        Some(Team::Red)
    );
}

#[test]
#[ignore]
fn task_4_blue_is_stronger() {
    assert_eq!(
        winner(&red::Motor::new(80), &blue::Motor::new(6)),
        Some(Team::Blue)
    );
}

#[test]
#[ignore]
fn task_4_both_are_equal() {
    assert_eq!(winner(&red::Motor::new(60), &blue::Motor::new(4)), None);
}

#[test]
#[ignore]
fn task_5_announce_red() {
    assert_eq!(
        announce_race(&red::Motor::new(80), &blue::Motor::new(4)),
        "Red wins!"
    );
}

#[test]
#[ignore]
fn task_5_announce_blue() {
    assert_eq!(
        announce_race(&red::Motor::new(80), &blue::Motor::new(6)),
        "Blue wins!"
    );
}

#[test]
#[ignore]
fn task_5_announce_a_draw() {
    assert_eq!(
        announce_race(&red::Motor::new(60), &blue::Motor::new(4)),
        "It is a draw."
    );
}
