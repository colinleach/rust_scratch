use elyses_enchantments::*;

#[test]
fn task_1_get_the_first_card() {
    assert_eq!(get_card(&[1, 2, 4, 1], 0), 1);
}

#[test]
#[ignore]
fn task_1_get_a_card_from_the_middle() {
    assert_eq!(get_card(&[1, 2, 4, 1], 2), 4);
}

#[test]
#[ignore]
fn task_1_get_the_last_card() {
    assert_eq!(get_card(&[9, 8, 7], 2), 7);
}

#[test]
#[ignore]
fn task_2_exchange_the_first_card() {
    let mut stack = vec![1, 2, 4, 1];
    exchange_card(&mut stack, 0, 7);
    assert_eq!(stack, [7, 2, 4, 1]);
}

#[test]
#[ignore]
fn task_2_exchange_a_card_in_the_middle() {
    let mut stack = vec![1, 2, 4, 1];
    exchange_card(&mut stack, 2, 6);
    assert_eq!(stack, [1, 2, 6, 1]);
}

#[test]
#[ignore]
fn task_3_insert_at_the_top() {
    let mut stack = vec![5, 9, 7, 1];
    insert_card_at_top(&mut stack, 8);
    assert_eq!(stack, [5, 9, 7, 1, 8]);
}

#[test]
#[ignore]
fn task_3_insert_at_the_top_of_an_empty_stack() {
    let mut stack = Vec::new();
    insert_card_at_top(&mut stack, 3);
    assert_eq!(stack, [3]);
}

#[test]
#[ignore]
fn task_4_remove_a_card_from_the_middle() {
    let mut stack = vec![3, 2, 6, 4, 8];
    assert_eq!(remove_card(&mut stack, 2), 6);
    assert_eq!(stack, [3, 2, 4, 8]);
}

#[test]
#[ignore]
fn task_4_remove_the_only_card() {
    let mut stack = vec![5];
    assert_eq!(remove_card(&mut stack, 0), 5);
    assert!(stack.is_empty());
}

#[test]
#[ignore]
fn task_5_remove_the_top_card() {
    let mut stack = vec![3, 2, 6, 4, 8];
    remove_card_from_top(&mut stack);
    assert_eq!(stack, [3, 2, 6, 4]);
}

#[test]
#[ignore]
fn task_5_remove_the_top_card_of_an_empty_stack() {
    let mut stack = Vec::new();
    remove_card_from_top(&mut stack);
    assert!(stack.is_empty());
}

#[test]
#[ignore]
fn task_6_insert_at_the_bottom() {
    let mut stack = vec![5, 9, 7, 1];
    insert_card_at_bottom(&mut stack, 8);
    assert_eq!(stack, [8, 5, 9, 7, 1]);
}

#[test]
#[ignore]
fn task_6_insert_at_the_bottom_of_an_empty_stack() {
    let mut stack = Vec::new();
    insert_card_at_bottom(&mut stack, 2);
    assert_eq!(stack, [2]);
}

#[test]
#[ignore]
fn task_7_right_size() {
    assert!(has_size(&[3, 2, 6, 4, 8], 5));
}

#[test]
#[ignore]
fn task_7_wrong_size() {
    assert!(!has_size(&[3, 2, 6, 4, 8], 4));
}

#[test]
#[ignore]
fn task_7_size_of_an_empty_stack() {
    assert!(has_size(&[], 0));
}

#[test]
#[ignore]
fn task_8_stack_of_five() {
    assert_eq!(new_stack(5), [1, 2, 3, 4, 5]);
}

#[test]
#[ignore]
fn task_8_stack_of_one() {
    assert_eq!(new_stack(1), [1]);
}

#[test]
#[ignore]
fn task_8_stack_of_none() {
    assert_eq!(new_stack(0), []);
}

#[test]
#[ignore]
fn task_9_move_a_card() {
    let mut stack = vec![5, 9, 7, 1];
    move_top_to_bottom(&mut stack);
    assert_eq!(stack, [1, 5, 9, 7]);
}

#[test]
#[ignore]
fn task_9_move_the_only_card() {
    let mut stack = vec![5];
    move_top_to_bottom(&mut stack);
    assert_eq!(stack, [5]);
}

#[test]
#[ignore]
fn task_9_move_nothing() {
    let mut stack = Vec::new();
    move_top_to_bottom(&mut stack);
    assert_eq!(stack, []);
}
