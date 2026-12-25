use hyperia_forex::*;

#[test]
fn task_1_add_two_amounts() {
    assert_eq!(
        HyperiaDollars(55) + HyperiaDollars(100),
        HyperiaDollars(155)
    );
}

#[test]
#[ignore]
fn task_1_add_a_debt() {
    assert_eq!(
        HyperiaDollars(55) + HyperiaDollars(-100),
        HyperiaDollars(-45)
    );
}

#[test]
#[ignore]
fn task_1_negative_of_an_amount() {
    assert_eq!(-HyperiaDollars(55), HyperiaDollars(-55));
}

#[test]
#[ignore]
fn task_1_negative_of_a_debt() {
    assert_eq!(-HyperiaDollars(-20), HyperiaDollars(20));
}

#[test]
#[ignore]
fn task_2_some_change() {
    assert_eq!(
        change(HyperiaDollars(100), HyperiaDollars(55)),
        HyperiaDollars(45)
    );
}

#[test]
#[ignore]
fn task_2_no_change() {
    assert_eq!(
        change(HyperiaDollars(55), HyperiaDollars(55)),
        HyperiaDollars(0)
    );
}

#[test]
#[ignore]
fn task_3_multiply_an_amount() {
    assert_eq!(HyperiaDollars(10) * 3, HyperiaDollars(30));
}

#[test]
#[ignore]
fn task_3_multiply_by_a_negative_number() {
    assert_eq!(HyperiaDollars(10) * -2, HyperiaDollars(-20));
}

#[test]
#[ignore]
fn task_4_exchange_an_amount() {
    assert_eq!(UsDollars(5) * ExchangeRate(1200), HyperiaDollars(6000));
}

#[test]
#[ignore]
fn task_4_exchange_a_debt() {
    assert_eq!(UsDollars(-2) * ExchangeRate(1500), HyperiaDollars(-3000));
}

#[test]
#[ignore]
fn task_5_total_of_several_amounts() {
    assert_eq!(
        total(&[HyperiaDollars(10), HyperiaDollars(25), HyperiaDollars(-5)]),
        HyperiaDollars(30)
    );
}

#[test]
#[ignore]
fn task_5_total_of_nothing() {
    assert_eq!(total(&[]), HyperiaDollars(0));
}
