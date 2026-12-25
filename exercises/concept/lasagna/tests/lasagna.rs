use lasagna::*;

#[test]
fn task_1_expected_minutes_in_oven() {
    assert_eq!(expected_minutes_in_oven(), 40);
}

#[test]
#[ignore]
fn task_2_remaining_minutes_at_the_start() {
    assert_eq!(remaining_minutes_in_oven(0), 40);
}

#[test]
#[ignore]
fn task_2_remaining_minutes_after_30_minutes() {
    assert_eq!(remaining_minutes_in_oven(30), 10);
}

#[test]
#[ignore]
fn task_2_remaining_minutes_when_ready() {
    assert_eq!(remaining_minutes_in_oven(40), 0);
}

#[test]
#[ignore]
fn task_3_preparation_time_for_one_layer() {
    assert_eq!(preparation_time_in_minutes(1), 2);
}

#[test]
#[ignore]
fn task_3_preparation_time_for_two_layers() {
    assert_eq!(preparation_time_in_minutes(2), 4);
}

#[test]
#[ignore]
fn task_3_preparation_time_for_no_layers() {
    assert_eq!(preparation_time_in_minutes(0), 0);
}

#[test]
#[ignore]
fn task_4_total_time_for_one_layer() {
    assert_eq!(total_time_in_minutes(1, 30), 32);
}

#[test]
#[ignore]
fn task_4_total_time_for_three_layers() {
    assert_eq!(total_time_in_minutes(3, 20), 26);
}

#[test]
#[ignore]
fn task_4_total_time_before_the_oven() {
    assert_eq!(total_time_in_minutes(3, 0), 6);
}
