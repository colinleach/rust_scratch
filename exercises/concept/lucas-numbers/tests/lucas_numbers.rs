use lucas_numbers::*;

#[test]
fn task_1_the_first_two_numbers() {
    let mut lucas = lucas_numbers();
    assert_eq!(lucas.next(), Some(2));
    assert_eq!(lucas.next(), Some(1));
}

#[test]
#[ignore]
fn task_1_the_following_numbers() {
    let mut lucas = lucas_numbers();
    lucas.next();
    lucas.next();
    assert_eq!(lucas.next(), Some(3));
    assert_eq!(lucas.next(), Some(4));
    assert_eq!(lucas.next(), Some(7));
    assert_eq!(lucas.next(), Some(11));
}

#[test]
#[ignore]
fn task_1_the_number_at_position_50() {
    assert_eq!(lucas_numbers().nth(50), Some(28_143_753_123));
}

#[test]
#[ignore]
fn task_2_first_ten_numbers() {
    assert_eq!(first_numbers(10), [2, 1, 3, 4, 7, 11, 18, 29, 47, 76]);
}

#[test]
#[ignore]
fn task_2_first_number() {
    assert_eq!(first_numbers(1), [2]);
}

#[test]
#[ignore]
fn task_2_no_numbers() {
    assert_eq!(first_numbers(0), []);
}

#[test]
#[ignore]
fn task_3_numbers_up_to_a_limit() {
    assert_eq!(numbers_up_to(20), [2, 1, 3, 4, 7, 11, 18]);
}

#[test]
#[ignore]
fn task_3_numbers_up_to_a_lucas_number() {
    assert_eq!(numbers_up_to(29), [2, 1, 3, 4, 7, 11, 18, 29]);
}

#[test]
#[ignore]
fn task_4_halve_a_power_of_two() {
    assert_eq!(Halving::new(64).sum::<u64>(), 127);
}

#[test]
#[ignore]
fn task_4_halve_nothing() {
    assert_eq!(Halving::new(0).count(), 0);
}

#[test]
#[ignore]
fn task_4_halve_until_the_end() {
    let mut halving = Halving::new(10);
    assert_eq!(halving.next(), Some(10));
    assert_eq!(halving.next(), Some(5));
    assert_eq!(halving.next(), Some(2));
    assert_eq!(halving.next(), Some(1));
    assert_eq!(halving.next(), None);
    assert_eq!(halving.next(), None);
}

#[test]
#[ignore]
fn task_4_halve_in_a_loop() {
    let mut steps = 0;
    for number in Halving::new(1000) {
        assert!(number > 0);
        steps += 1;
    }
    assert_eq!(steps, 10);
}
