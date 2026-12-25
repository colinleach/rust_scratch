use annalyns_infiltration::*;

#[test]
fn task_1_knight_is_awake() {
    assert!(!can_fast_attack(true));
}

#[test]
#[ignore]
fn task_1_knight_is_sleeping() {
    assert!(can_fast_attack(false));
}

#[test]
#[ignore]
fn task_2_everyone_is_sleeping() {
    assert!(!can_spy(false, false, false));
}

#[test]
#[ignore]
fn task_2_only_the_knight_is_awake() {
    assert!(can_spy(true, false, false));
}

#[test]
#[ignore]
fn task_2_only_the_archer_is_awake() {
    assert!(can_spy(false, true, false));
}

#[test]
#[ignore]
fn task_2_only_the_prisoner_is_awake() {
    assert!(can_spy(false, false, true));
}

#[test]
#[ignore]
fn task_2_everyone_is_awake() {
    assert!(can_spy(true, true, true));
}

#[test]
#[ignore]
fn task_3_both_are_sleeping() {
    assert!(!can_signal_prisoner(false, false));
}

#[test]
#[ignore]
fn task_3_only_the_prisoner_is_awake() {
    assert!(can_signal_prisoner(false, true));
}

#[test]
#[ignore]
fn task_3_only_the_archer_is_awake() {
    assert!(!can_signal_prisoner(true, false));
}

#[test]
#[ignore]
fn task_3_both_are_awake() {
    assert!(!can_signal_prisoner(true, true));
}

#[test]
#[ignore]
fn task_4_everyone_is_sleeping_without_the_dog() {
    assert!(!can_free_prisoner(false, false, false, false));
}

#[test]
#[ignore]
fn task_4_everyone_is_sleeping_with_the_dog() {
    assert!(can_free_prisoner(false, false, false, true));
}

#[test]
#[ignore]
fn task_4_only_the_prisoner_is_awake_without_the_dog() {
    assert!(can_free_prisoner(false, false, true, false));
}

#[test]
#[ignore]
fn task_4_only_the_prisoner_is_awake_with_the_dog() {
    assert!(can_free_prisoner(false, false, true, true));
}

#[test]
#[ignore]
fn task_4_only_the_archer_is_awake_without_the_dog() {
    assert!(!can_free_prisoner(false, true, false, false));
}

#[test]
#[ignore]
fn task_4_only_the_archer_is_awake_with_the_dog() {
    assert!(!can_free_prisoner(false, true, false, true));
}

#[test]
#[ignore]
fn task_4_archer_and_prisoner_are_awake_without_the_dog() {
    assert!(!can_free_prisoner(false, true, true, false));
}

#[test]
#[ignore]
fn task_4_archer_and_prisoner_are_awake_with_the_dog() {
    assert!(!can_free_prisoner(false, true, true, true));
}

#[test]
#[ignore]
fn task_4_only_the_knight_is_awake_without_the_dog() {
    assert!(!can_free_prisoner(true, false, false, false));
}

#[test]
#[ignore]
fn task_4_only_the_knight_is_awake_with_the_dog() {
    assert!(can_free_prisoner(true, false, false, true));
}

#[test]
#[ignore]
fn task_4_knight_and_prisoner_are_awake_without_the_dog() {
    assert!(!can_free_prisoner(true, false, true, false));
}

#[test]
#[ignore]
fn task_4_knight_and_prisoner_are_awake_with_the_dog() {
    assert!(can_free_prisoner(true, false, true, true));
}

#[test]
#[ignore]
fn task_4_everyone_is_awake_without_the_dog() {
    assert!(!can_free_prisoner(true, true, true, false));
}

#[test]
#[ignore]
fn task_4_everyone_is_awake_with_the_dog() {
    assert!(!can_free_prisoner(true, true, true, true));
}
