use election_day::*;

#[test]
fn task_1_votes_in_a_counter() {
    assert_eq!(vote_count(&3), 3);
}

#[test]
#[ignore]
fn task_1_votes_in_an_empty_counter() {
    assert_eq!(vote_count(&0), 0);
}

#[test]
#[ignore]
fn task_2_add_votes_to_a_counter() {
    let mut counter = 3;
    add_votes(&mut counter, 2);
    assert_eq!(counter, 5);
}

#[test]
#[ignore]
fn task_2_add_votes_twice() {
    let mut counter = 0;
    add_votes(&mut counter, 10);
    add_votes(&mut counter, 7);
    assert_eq!(counter, 17);
}

#[test]
#[ignore]
fn task_3_ballots_for_yes() {
    let mut yes = 4;
    let mut no = 6;
    count_ballot("yes", &mut yes, &mut no);
    count_ballot("yes", &mut yes, &mut no);
    assert_eq!((yes, no), (6, 6));
}

#[test]
#[ignore]
fn task_3_ballot_for_no() {
    let mut yes = 4;
    let mut no = 6;
    count_ballot("no", &mut yes, &mut no);
    assert_eq!((yes, no), (4, 7));
}

#[test]
#[ignore]
fn task_3_invalid_ballot() {
    let mut yes = 4;
    let mut no = 6;
    count_ballot("maybe", &mut yes, &mut no);
    assert_eq!((yes, no), (4, 6));
}

#[test]
#[ignore]
fn task_4_transfer_votes() {
    let mut from = 12;
    let mut to = 30;
    transfer_votes(&mut from, &mut to);
    assert_eq!((from, to), (0, 42));
}

#[test]
#[ignore]
fn task_4_transfer_no_votes() {
    let mut from = 0;
    let mut to = 30;
    transfer_votes(&mut from, &mut to);
    assert_eq!((from, to), (0, 30));
}

#[test]
#[ignore]
fn task_5_result_for_john() {
    assert_eq!(display_result("John", &32), "John (32)");
}

#[test]
#[ignore]
fn task_5_result_for_nobody() {
    assert_eq!(display_result("Nobody", &0), "Nobody (0)");
}

#[test]
#[ignore]
fn task_6_announce_the_president() {
    let mut name = "Mary".to_string();
    announce_president(&mut name);
    assert_eq!(name, "Mary, president");
}

#[test]
#[ignore]
fn task_6_announce_another_president() {
    let mut name = "Xuân Jing".to_string();
    announce_president(&mut name);
    assert_eq!(name, "Xuân Jing, president");
}
