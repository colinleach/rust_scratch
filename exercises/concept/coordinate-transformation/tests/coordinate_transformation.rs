use coordinate_transformation::*;

#[test]
fn task_1_translate_to_the_right() {
    assert_eq!(translate(2, 0)((4, 8)), (6, 8));
}

#[test]
#[ignore]
fn task_1_translate_by_a_negative_distance() {
    assert_eq!(translate(-6, 10)((9, -3)), (3, 7));
}

#[test]
#[ignore]
fn task_1_translate_several_points() {
    let move_right = translate(2, 0);
    assert_eq!(move_right((0, 0)), (2, 0));
    assert_eq!(move_right((-2, 5)), (0, 5));
}

#[test]
#[ignore]
fn task_2_scale_both_coordinates() {
    assert_eq!(scale(2, 2)((6, -3)), (12, -6));
}

#[test]
#[ignore]
fn task_2_scale_the_coordinates_differently() {
    assert_eq!(scale(3, 10)((-5, 4)), (-15, 40));
}

#[test]
#[ignore]
fn task_2_scale_several_points() {
    let double = scale(2, 2);
    assert_eq!(double((1, 1)), (2, 2));
    assert_eq!(double((0, -7)), (0, -14));
}

#[test]
#[ignore]
fn task_3_transform_all_points() {
    assert_eq!(
        transform_all(&[(0, 0), (1, 2), (3, 4)], |(x, y)| (y, x)),
        [(0, 0), (2, 1), (4, 3)]
    );
}

#[test]
#[ignore]
fn task_3_transform_no_points() {
    assert_eq!(transform_all(&[], |point| point), []);
}

#[test]
#[ignore]
fn task_3_transform_with_a_variable_from_outside() {
    let height = 100;
    let flipped = transform_all(&[(5, 10), (6, 100)], |(x, y)| (x, height - y));
    assert_eq!(flipped, [(5, 90), (6, 0)]);
}

#[test]
#[ignore]
fn task_4_compose_in_order() {
    let transformation = compose(|(x, y)| (x + 2, y), |(x, y)| (x * 2, y * 2));
    assert_eq!(transformation((0, 1)), (4, 2));
}

#[test]
#[ignore]
fn task_4_compose_in_the_other_order() {
    let transformation = compose(|(x, y)| (x * 2, y * 2), |(x, y)| (x + 2, y));
    assert_eq!(transformation((0, 1)), (2, 2));
}

#[test]
#[ignore]
fn task_4_compose_three_transformations() {
    let transformation = compose(translate(1, 1), compose(scale(2, 3), translate(-1, -1)));
    assert_eq!(transformation((1, 1)), (3, 5));
}

#[test]
#[ignore]
fn task_5_move_a_pen() {
    let mut pen = pen((0, 0));
    assert_eq!(pen(5, 0), (5, 0));
    assert_eq!(pen(0, 3), (5, 3));
    assert_eq!(pen(-5, 1), (0, 4));
}

#[test]
#[ignore]
fn task_5_move_two_pens() {
    let mut first = pen((0, 0));
    let mut second = pen((10, 10));
    assert_eq!(first(1, 1), (1, 1));
    assert_eq!(second(1, 1), (11, 11));
    assert_eq!(first(1, 1), (2, 2));
}
