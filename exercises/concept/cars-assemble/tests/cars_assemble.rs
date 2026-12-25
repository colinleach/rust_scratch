use cars_assemble::*;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, but got {actual}"
    );
}

#[test]
fn task_1_success_rate_at_speed_0() {
    assert_close(success_rate(0), 0.0);
}

#[test]
#[ignore]
fn task_1_success_rate_at_speed_1() {
    assert_close(success_rate(1), 1.0);
}

#[test]
#[ignore]
fn task_1_success_rate_at_speed_4() {
    assert_close(success_rate(4), 1.0);
}

#[test]
#[ignore]
fn task_1_success_rate_at_speed_5() {
    assert_close(success_rate(5), 0.9);
}

#[test]
#[ignore]
fn task_1_success_rate_at_speed_8() {
    assert_close(success_rate(8), 0.9);
}

#[test]
#[ignore]
fn task_1_success_rate_at_speed_9() {
    assert_close(success_rate(9), 0.8);
}

#[test]
#[ignore]
fn task_1_success_rate_at_speed_10() {
    assert_close(success_rate(10), 0.77);
}

#[test]
#[ignore]
fn task_2_production_rate_at_speed_0() {
    assert_close(production_rate_per_hour(0), 0.0);
}

#[test]
#[ignore]
fn task_2_production_rate_at_speed_1() {
    assert_close(production_rate_per_hour(1), 221.0);
}

#[test]
#[ignore]
fn task_2_production_rate_at_speed_4() {
    assert_close(production_rate_per_hour(4), 884.0);
}

#[test]
#[ignore]
fn task_2_production_rate_at_speed_7() {
    assert_close(production_rate_per_hour(7), 1392.3);
}

#[test]
#[ignore]
fn task_2_production_rate_at_speed_9() {
    assert_close(production_rate_per_hour(9), 1591.2);
}

#[test]
#[ignore]
fn task_2_production_rate_at_speed_10() {
    assert_close(production_rate_per_hour(10), 1701.7);
}

#[test]
#[ignore]
fn task_3_working_items_at_speed_0() {
    assert_eq!(working_items_per_minute(0), 0);
}

#[test]
#[ignore]
fn task_3_working_items_at_speed_1() {
    assert_eq!(working_items_per_minute(1), 3);
}

#[test]
#[ignore]
fn task_3_working_items_at_speed_5() {
    assert_eq!(working_items_per_minute(5), 16);
}

#[test]
#[ignore]
fn task_3_working_items_at_speed_8() {
    assert_eq!(working_items_per_minute(8), 26);
}

#[test]
#[ignore]
fn task_3_working_items_at_speed_9() {
    assert_eq!(working_items_per_minute(9), 26);
}

#[test]
#[ignore]
fn task_3_working_items_at_speed_10() {
    assert_eq!(working_items_per_minute(10), 28);
}
