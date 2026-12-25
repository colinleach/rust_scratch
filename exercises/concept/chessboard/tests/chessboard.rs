use chessboard::*;

#[test]
fn task_1_rank_range() {
    assert_eq!(rank_range(), 1..=8);
}

#[test]
#[ignore]
fn task_2_file_range() {
    assert_eq!(file_range(), 'A'..='H');
}

#[test]
#[ignore]
fn task_3_a_square_in_the_middle() {
    assert!(is_valid_square('C', 5));
}

#[test]
#[ignore]
fn task_3_the_first_corner() {
    assert!(is_valid_square('A', 1));
}

#[test]
#[ignore]
fn task_3_the_opposite_corner() {
    assert!(is_valid_square('H', 8));
}

#[test]
#[ignore]
fn task_3_rank_too_low() {
    assert!(!is_valid_square('B', 0));
}

#[test]
#[ignore]
fn task_3_rank_too_high() {
    assert!(!is_valid_square('B', 9));
}

#[test]
#[ignore]
fn task_3_file_too_far() {
    assert!(!is_valid_square('I', 3));
}

#[test]
#[ignore]
fn task_3_file_in_lower_case() {
    assert!(!is_valid_square('c', 5));
}

#[test]
#[ignore]
fn task_4_grains_on_the_first_square() {
    assert_eq!(grains_on_square(1), 1);
}

#[test]
#[ignore]
fn task_4_grains_on_the_second_square() {
    assert_eq!(grains_on_square(2), 2);
}

#[test]
#[ignore]
fn task_4_grains_on_the_fourth_square() {
    assert_eq!(grains_on_square(4), 8);
}

#[test]
#[ignore]
fn task_4_grains_on_the_last_square() {
    assert_eq!(grains_on_square(64), 9_223_372_036_854_775_808);
}

#[test]
#[ignore]
fn task_5_grains_on_one_light_square() {
    assert_eq!(grains_on_light_squares(1), 1);
}

#[test]
#[ignore]
fn task_5_grains_up_to_a_dark_square() {
    assert_eq!(grains_on_light_squares(2), 1);
}

#[test]
#[ignore]
fn task_5_grains_on_three_light_squares() {
    assert_eq!(grains_on_light_squares(5), 21);
}

#[test]
#[ignore]
fn task_5_grains_on_the_light_squares_of_a_rank() {
    assert_eq!(grains_on_light_squares(8), 85);
}

#[test]
#[ignore]
fn task_5_grains_on_no_squares() {
    assert_eq!(grains_on_light_squares(0), 0);
}
