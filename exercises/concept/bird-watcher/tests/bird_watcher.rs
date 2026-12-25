use bird_watcher::*;

#[test]
fn task_1_total_of_a_week() {
    assert_eq!(total_bird_count(&[9, 0, 8, 4, 5, 1, 3]), 30);
}

#[test]
#[ignore]
fn task_1_total_of_two_weeks() {
    assert_eq!(
        total_bird_count(&[2, 5, 0, 7, 4, 1, 3, 0, 2, 5, 0, 1, 3, 1]),
        34
    );
}

#[test]
#[ignore]
fn task_1_total_of_no_days() {
    assert_eq!(total_bird_count(&[]), 0);
}

#[test]
#[ignore]
fn task_2_birds_in_the_first_week() {
    assert_eq!(
        birds_in_week(&[3, 0, 5, 1, 0, 4, 1, 0, 3, 4, 3, 0, 8, 0], 1),
        14
    );
}

#[test]
#[ignore]
fn task_2_birds_in_the_last_week() {
    assert_eq!(
        birds_in_week(&[2, 5, 0, 7, 4, 1, 3, 0, 2, 5, 0, 1, 3, 1], 2),
        12
    );
}

#[test]
#[ignore]
fn task_2_birds_in_a_week_in_the_middle() {
    assert_eq!(
        birds_in_week(
            &[
                4, 7, 3, 2, 1, 1, 2, 0, 2, 3, 2, 7, 1, 3, 0, 6, 5, 3, 7, 2, 3
            ],
            2
        ),
        18
    );
}

#[test]
#[ignore]
fn task_3_a_day_without_birds() {
    assert!(has_day_without_birds(&[5, 3, 0, 7]));
}

#[test]
#[ignore]
fn task_3_no_day_without_birds() {
    assert!(!has_day_without_birds(&[5, 3, 10, 7]));
}

#[test]
#[ignore]
fn task_4_some_busy_days() {
    assert_eq!(busy_days(&[4, 9, 5, 7, 8, 8, 2], 5), 5);
}

#[test]
#[ignore]
fn task_4_no_busy_days() {
    assert_eq!(busy_days(&[1, 2, 3], 5), 0);
}

#[test]
#[ignore]
fn task_5_last_week_of_two() {
    assert_eq!(
        last_week(&[2, 5, 0, 7, 4, 1, 3, 0, 2, 5, 0, 1, 3, 1]),
        [0, 2, 5, 0, 1, 3, 1]
    );
}

#[test]
#[ignore]
fn task_5_last_week_of_eight_days() {
    assert_eq!(last_week(&[1, 2, 3, 4, 5, 6, 7, 8]), [2, 3, 4, 5, 6, 7, 8]);
}

#[test]
#[ignore]
fn task_5_last_week_of_seven_days() {
    assert_eq!(last_week(&[1, 2, 3, 4, 5, 6, 7]), [1, 2, 3, 4, 5, 6, 7]);
}

#[test]
#[ignore]
fn task_5_last_week_of_three_days() {
    assert_eq!(last_week(&[4, 0, 6]), [4, 0, 6]);
}

#[test]
#[ignore]
fn task_6_fix_an_even_number_of_days() {
    let mut birds = vec![2, 5, 0, 7, 4, 1];
    fix_bird_count_log(&mut birds);
    assert_eq!(birds, [3, 5, 1, 7, 5, 1]);
}

#[test]
#[ignore]
fn task_6_fix_an_odd_number_of_days() {
    let mut birds = vec![3, 0, 5, 1, 0, 4, 1];
    fix_bird_count_log(&mut birds);
    assert_eq!(birds, [4, 0, 6, 1, 1, 4, 2]);
}

#[test]
#[ignore]
fn task_6_fix_an_empty_log() {
    let mut birds: Vec<u32> = Vec::new();
    fix_bird_count_log(&mut birds);
    assert!(birds.is_empty());
}
