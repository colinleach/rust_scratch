use cheese_club::*;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, but got {actual}"
    );
}

#[test]
fn task_1_emphatic_ratings() {
    assert!(is_emphatic(&[1, 5, 5, 1, 5]));
}

#[test]
#[ignore]
fn task_1_ratings_that_are_not_emphatic() {
    assert!(!is_emphatic(&[2, 3, 4, 4, 1]));
}

#[test]
#[ignore]
fn task_1_a_single_nuance() {
    assert!(!is_emphatic(&[1, 5, 5, 4]));
}

#[test]
#[ignore]
fn task_1_no_ratings() {
    assert!(is_emphatic(&[]));
}

#[test]
#[ignore]
fn task_2_binary_ratings() {
    assert_eq!(to_binary(&[1, 1, 5, 5, 1]), [0, 0, 1, 1, 0]);
}

#[test]
#[ignore]
fn task_2_no_binary_ratings() {
    assert_eq!(to_binary(&[]), []);
}

#[test]
#[ignore]
fn task_3_average_of_some_ratings() {
    assert_close(average_rating(&[2, 3, 5, 4]), 3.5);
}

#[test]
#[ignore]
fn task_3_average_of_equal_ratings() {
    assert_close(average_rating(&[4, 4, 4]), 4.0);
}

#[test]
#[ignore]
fn task_3_average_of_no_ratings() {
    assert_close(average_rating(&[]), 0.0);
}

#[test]
#[ignore]
fn task_4_some_emphatic_customers() {
    let customers = [
        ("Ada", vec![2, 3, 5, 1, 1]),
        ("Bob", vec![1, 1, 5, 5, 1]),
        ("Cyd", vec![4, 5, 5, 3, 2]),
        ("Dan", vec![5, 5, 1, 1, 5]),
    ];
    assert_eq!(emphatic_customers(&customers), ["Bob", "Dan"]);
}

#[test]
#[ignore]
fn task_4_no_emphatic_customers() {
    let customers = [("Ada", vec![2, 3, 5, 1, 1]), ("Cyd", vec![4, 5, 5, 3, 2])];
    assert!(emphatic_customers(&customers).is_empty());
}

#[test]
#[ignore]
fn task_5_ranking_of_three_cheeses() {
    assert_eq!(
        ranking(&["Gouda", "Brie", "Feta"]),
        ["1. Gouda", "2. Brie", "3. Feta"]
    );
}

#[test]
#[ignore]
fn task_5_ranking_of_no_cheeses() {
    assert_eq!(ranking(&[]).len(), 0);
}

#[test]
#[ignore]
fn task_6_a_cheese_for_everyone() {
    assert_eq!(
        deliveries(&["Ada", "Bob"], &["Gouda", "Brie"]),
        ["Ada gets Gouda", "Bob gets Brie"]
    );
}

#[test]
#[ignore]
fn task_6_more_customers_than_cheeses() {
    assert_eq!(
        deliveries(&["Ada", "Bob", "Cyd"], &["Feta"]),
        ["Ada gets Feta"]
    );
}

#[test]
#[ignore]
fn task_6_more_cheeses_than_customers() {
    assert_eq!(deliveries(&["Ada"], &["Feta", "Brie"]), ["Ada gets Feta"]);
}
