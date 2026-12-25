use cloakroom::*;

#[test]
fn task_1_hand_in_a_coat() {
    assert_eq!(
        hand_in("red coat".to_string(), 7),
        (7, (7, "red coat".to_string()))
    );
}

#[test]
#[ignore]
fn task_1_hand_in_another_coat() {
    assert_eq!(
        hand_in("duffel coat".to_string(), 112),
        (112, (112, "duffel coat".to_string()))
    );
}

#[test]
#[ignore]
fn task_2_collect_a_coat() {
    assert_eq!(collect((7, "red coat".to_string())), "red coat");
}

#[test]
#[ignore]
fn task_2_collect_what_was_handed_in() {
    let (_, entry) = hand_in("blue parka".to_string(), 3);
    assert_eq!(collect(entry), "blue parka");
}

#[test]
#[ignore]
fn task_3_swap_two_coats() {
    let left = (3, "red coat".to_string());
    let right = (4, "blue parka".to_string());
    let (new_left, new_right) = swap_coats(left, right);
    assert_eq!(new_left, (3, "blue parka".to_string()));
    assert_eq!(new_right, (4, "red coat".to_string()));
}

#[test]
#[ignore]
fn task_3_swap_two_coats_twice() {
    let left = (3, "red coat".to_string());
    let right = (4, "blue parka".to_string());
    let (left, right) = swap_coats(left, right);
    let (left, right) = swap_coats(left, right);
    assert_eq!(left, (3, "red coat".to_string()));
    assert_eq!(right, (4, "blue parka".to_string()));
}

#[test]
#[ignore]
fn task_4_notice_about_a_coat() {
    assert_eq!(
        write_notice("red coat".to_string()),
        ("red coat".to_string(), "Found: red coat".to_string())
    );
}

#[test]
#[ignore]
fn task_4_notice_about_another_coat() {
    assert_eq!(
        write_notice("grey cape".to_string()),
        ("grey cape".to_string(), "Found: grey cape".to_string())
    );
}

#[test]
#[ignore]
fn task_5_twin_of_a_coat() {
    assert_eq!(
        make_twin("red coat".to_string()),
        ("red coat".to_string(), "red coat".to_string())
    );
}

#[test]
#[ignore]
fn task_5_twin_of_another_coat() {
    assert_eq!(
        make_twin("fur hat".to_string()),
        ("fur hat".to_string(), "fur hat".to_string())
    );
}
