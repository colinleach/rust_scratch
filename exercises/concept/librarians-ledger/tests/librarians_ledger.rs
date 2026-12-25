use librarians_ledger::*;

#[test]
fn task_1_balance_that_stays_above_zero() {
    assert_eq!(final_balance(100, &[50, -30, 20]), 140);
}

#[test]
#[ignore]
fn task_1_balance_with_a_payment_that_is_too_large() {
    assert_eq!(final_balance(100, &[50, -200, 30]), 30);
}

#[test]
#[ignore]
fn task_1_balance_with_a_large_payment_at_the_end() {
    assert_eq!(final_balance(500, &[100, -300, -350]), 0);
}

#[test]
#[ignore]
fn task_1_balance_that_starts_with_zero() {
    assert_eq!(final_balance(0, &[-10, 50]), 50);
}

#[test]
#[ignore]
fn task_1_balance_without_transactions() {
    assert_eq!(final_balance(75, &[]), 75);
}

#[test]
#[ignore]
fn task_2_number_with_several_digits() {
    assert_eq!(account_number(&[4, 0, 7]), 407);
}

#[test]
#[ignore]
fn task_2_number_that_starts_with_zero() {
    assert_eq!(account_number(&[0, 0, 1, 2]), 12);
}

#[test]
#[ignore]
fn task_2_number_without_digits() {
    assert_eq!(account_number(&[]), 0);
}

#[test]
#[ignore]
fn task_3_summary_of_fines_and_payments() {
    assert_eq!(
        summarize(&[50, -30, -20, 100]),
        Summary {
            fines: 150,
            payments: 50
        }
    );
}

#[test]
#[ignore]
fn task_3_summary_of_payments_only() {
    assert_eq!(
        summarize(&[-5, -10]),
        Summary {
            fines: 0,
            payments: 15
        }
    );
}

#[test]
#[ignore]
fn task_3_summary_of_nothing() {
    assert_eq!(
        summarize(&[]),
        Summary {
            fines: 0,
            payments: 0
        }
    );
}

#[test]
#[ignore]
fn task_4_running_balance() {
    assert_eq!(running_balance(&[50, -30, -20, 100]), [50, 20, 0, 100]);
}

#[test]
#[ignore]
fn task_4_running_balance_below_zero() {
    assert_eq!(running_balance(&[10, -30, 5]), [10, -20, -15]);
}

#[test]
#[ignore]
fn task_4_running_balance_of_nothing() {
    assert_eq!(running_balance(&[]), []);
}

#[test]
#[ignore]
fn task_5_hours_with_several_shifts() {
    assert_eq!(opening_hours(&[(12, 17), (9, 13), (15, 20)]), Some((9, 20)));
}

#[test]
#[ignore]
fn task_5_hours_with_a_long_shift() {
    assert_eq!(opening_hours(&[(8, 18), (10, 12)]), Some((8, 18)));
}

#[test]
#[ignore]
fn task_5_hours_with_one_shift() {
    assert_eq!(opening_hours(&[(10, 14)]), Some((10, 14)));
}

#[test]
#[ignore]
fn task_5_hours_without_shifts() {
    assert_eq!(opening_hours(&[]), None);
}
