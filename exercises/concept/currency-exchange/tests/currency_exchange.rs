use currency_exchange::*;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, but got {actual}"
    );
}

#[test]
fn task_1_exchange_at_a_rate_above_one() {
    assert_close(exchange_money(127.5, 1.2), 106.25);
}

#[test]
#[ignore]
fn task_1_exchange_at_a_rate_below_one() {
    assert_close(exchange_money(100.0, 0.8), 125.0);
}

#[test]
#[ignore]
fn task_1_exchange_a_large_amount() {
    assert_close(exchange_money(100_000.0, 10.0), 10_000.0);
}

#[test]
#[ignore]
fn task_2_change_after_an_exchange() {
    assert_close(get_change(127.5, 120.0), 7.5);
}

#[test]
#[ignore]
fn task_2_change_after_exchanging_everything() {
    assert_close(get_change(75.0, 75.0), 0.0);
}

#[test]
#[ignore]
fn task_2_change_after_exchanging_nothing() {
    assert_close(get_change(463.5, 0.0), 463.5);
}

#[test]
#[ignore]
fn task_3_value_of_many_small_bills() {
    assert_eq!(get_value_of_bills(5, 128), 640);
}

#[test]
#[ignore]
fn task_3_value_of_large_bills() {
    assert_eq!(get_value_of_bills(10_000, 128), 1_280_000);
}

#[test]
#[ignore]
fn task_3_value_of_no_bills() {
    assert_eq!(get_value_of_bills(50, 0), 0);
}

#[test]
#[ignore]
fn task_4_number_of_bills_with_a_leftover() {
    assert_eq!(get_number_of_bills(127.5, 5), 25);
}

#[test]
#[ignore]
fn task_4_number_of_bills_in_an_exact_amount() {
    assert_eq!(get_number_of_bills(200.0, 50), 4);
}

#[test]
#[ignore]
fn task_4_number_of_bills_is_not_rounded_up() {
    assert_eq!(get_number_of_bills(39.99, 20), 1);
}

#[test]
#[ignore]
fn task_4_number_of_bills_in_a_small_amount() {
    assert_eq!(get_number_of_bills(4.75, 5), 0);
}

#[test]
#[ignore]
fn task_5_leftover_after_several_bills() {
    assert_close(get_leftover_of_bills(127.5, 20), 7.5);
}

#[test]
#[ignore]
fn task_5_leftover_of_an_exact_amount() {
    assert_close(get_leftover_of_bills(200.0, 50), 0.0);
}

#[test]
#[ignore]
fn task_5_leftover_of_a_small_amount() {
    assert_close(get_leftover_of_bills(4.75, 5), 4.75);
}

#[test]
#[ignore]
fn task_6_exchangeable_value_in_large_bills() {
    assert_eq!(exchangeable_value(127.25, 1.20, 10, 20), 80);
}

#[test]
#[ignore]
fn task_6_exchangeable_value_in_small_bills() {
    assert_eq!(exchangeable_value(127.25, 1.20, 10, 5), 95);
}

#[test]
#[ignore]
fn task_6_exchangeable_value_without_a_spread() {
    assert_eq!(exchangeable_value(100.0, 2.0, 0, 10), 50);
}

#[test]
#[ignore]
fn task_6_exchangeable_value_less_than_a_bill() {
    assert_eq!(exchangeable_value(127.25, 1.20, 10, 500), 0);
}
