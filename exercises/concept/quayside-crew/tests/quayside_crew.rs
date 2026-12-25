use quayside_crew::*;

#[test]
fn task_1_weigh_a_crate() {
    assert_eq!(weigh_crate(&[12, 8, 15]), 35);
}

#[test]
#[ignore]
fn task_1_weigh_an_empty_crate() {
    assert_eq!(weigh_crate(&[]), 0);
}

#[test]
#[ignore]
fn task_2_weigh_several_crates() {
    assert_eq!(
        weigh_all(vec![vec![5, 5], vec![11], vec![3, 4, 5]]),
        [10, 11, 12]
    );
}

#[test]
#[ignore]
fn task_2_weigh_no_crates() {
    assert_eq!(weigh_all(vec![]), []);
}

#[test]
#[ignore]
fn task_2_weigh_many_crates_in_order() {
    let mut crates = Vec::new();
    let mut weights = Vec::new();
    for number in 0..50 {
        crates.push(vec![number, 1]);
        weights.push(number + 1);
    }
    assert_eq!(weigh_all(crates), weights);
}

#[test]
#[ignore]
fn task_3_hoist_a_light_crate() {
    assert_eq!(try_hoist(35), Some(35));
}

#[test]
#[ignore]
fn task_3_hoist_a_crate_at_the_limit() {
    assert_eq!(try_hoist(1000), Some(1000));
}

#[test]
#[ignore]
fn task_3_hoist_a_heavy_crate() {
    assert_eq!(try_hoist(1001), None);
}

#[test]
#[ignore]
fn task_4_weigh_two_ships() {
    assert_eq!(weigh_ships(&[10, 20, 30], &[5, 6]), (60, 11));
}

#[test]
#[ignore]
fn task_4_weigh_an_empty_ship() {
    assert_eq!(weigh_ships(&[], &[7]), (0, 7));
}

#[test]
#[ignore]
fn task_5_load_some_cargo() {
    assert_eq!(load_cargo(vec![vec![5, 5], vec![10], vec![3, 4, 5]]), 32);
}

#[test]
#[ignore]
fn task_5_load_a_lot_of_cargo() {
    assert_eq!(load_cargo(vec![vec![1, 2, 3]; 100]), 600);
}

#[test]
#[ignore]
fn task_5_load_no_cargo() {
    assert_eq!(load_cargo(vec![]), 0);
}
