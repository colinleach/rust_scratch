use interest_is_interesting::*;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, but got {actual}"
    );
}

#[test]
fn task_1_rate_for_an_empty_account() {
    assert_close(interest_rate(0.0), 0.5);
}

#[test]
#[ignore]
fn task_1_rate_for_a_small_balance() {
    assert_close(interest_rate(999.99), 0.5);
}

#[test]
#[ignore]
fn task_1_rate_at_the_first_limit() {
    assert_close(interest_rate(1000.0), 1.621);
}

#[test]
#[ignore]
fn task_1_rate_for_a_medium_balance() {
    assert_close(interest_rate(4999.99), 1.621);
}

#[test]
#[ignore]
fn task_1_rate_at_the_second_limit() {
    assert_close(interest_rate(5000.0), 2.475);
}

#[test]
#[ignore]
fn task_1_rate_for_a_large_balance() {
    assert_close(interest_rate(5_639_998.75), 2.475);
}

#[test]
#[ignore]
fn task_2_update_of_an_empty_account() {
    assert_close(annual_balance_update(0.0), 0.0);
}

#[test]
#[ignore]
fn task_2_update_of_a_small_balance() {
    assert_close(annual_balance_update(200.0), 201.0);
}

#[test]
#[ignore]
fn task_2_update_of_a_medium_balance() {
    assert_close(annual_balance_update(2000.0), 2032.42);
}

#[test]
#[ignore]
fn task_2_update_of_a_large_balance() {
    assert_close(annual_balance_update(10_000.0), 10_247.5);
}

#[test]
#[ignore]
fn task_3_balance_after_no_years() {
    assert_close(balance_after_years(1234.5, 0), 1234.5);
}

#[test]
#[ignore]
fn task_3_balance_after_one_year() {
    assert_close(balance_after_years(200.0, 1), 201.0);
}

#[test]
#[ignore]
fn task_3_balance_after_two_years() {
    assert_close(balance_after_years(200.0, 2), 202.005);
}

#[test]
#[ignore]
fn task_3_balance_after_years_with_a_change_of_rate() {
    // The rate goes up after the first year.
    assert_close(balance_after_years(996.0, 2), 1017.2058858);
}

#[test]
#[ignore]
fn task_4_target_reached_already() {
    assert_eq!(years_until_desired_balance(100.0, 100.0), 0);
}

#[test]
#[ignore]
fn task_4_target_below_the_balance() {
    assert_eq!(years_until_desired_balance(100.0, 50.0), 0);
}

#[test]
#[ignore]
fn task_4_target_reached_after_one_year() {
    assert_eq!(years_until_desired_balance(200.0, 200.5), 1);
}

#[test]
#[ignore]
fn task_4_target_for_a_small_balance() {
    assert_eq!(years_until_desired_balance(200.75, 214.88), 14);
}

#[test]
#[ignore]
fn task_4_target_for_a_large_balance() {
    assert_eq!(years_until_desired_balance(10_000.0, 20_000.0), 29);
}
