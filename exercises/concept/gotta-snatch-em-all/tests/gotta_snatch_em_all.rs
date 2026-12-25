use gotta_snatch_em_all::*;
use std::collections::HashSet;

fn collection(cards: &[&str]) -> HashSet<String> {
    let mut collection = HashSet::new();
    for card in cards {
        collection.insert(card.to_string());
    }
    collection
}

#[test]
fn task_1_new_collection() {
    assert_eq!(new_collection("Newthree"), collection(&["Newthree"]));
}

#[test]
#[ignore]
fn task_2_add_a_new_card() {
    let mut cards = collection(&["Newthree"]);
    assert!(add_card(&mut cards, "Scientuna"));
    assert_eq!(cards, collection(&["Newthree", "Scientuna"]));
}

#[test]
#[ignore]
fn task_2_add_a_card_that_is_there() {
    let mut cards = collection(&["Newthree", "Scientuna"]);
    assert!(!add_card(&mut cards, "Scientuna"));
    assert_eq!(cards, collection(&["Newthree", "Scientuna"]));
}

#[test]
#[ignore]
fn task_3_good_trade() {
    assert!(is_good_trade(
        &collection(&["Scientuna"]),
        "Scientuna",
        "Newthree"
    ));
}

#[test]
#[ignore]
fn task_3_trade_for_a_card_that_you_have() {
    assert!(!is_good_trade(
        &collection(&["Newthree", "Scientuna"]),
        "Scientuna",
        "Newthree"
    ));
}

#[test]
#[ignore]
fn task_3_trade_a_card_that_you_do_not_have() {
    assert!(!is_good_trade(
        &collection(&["Newthree"]),
        "Scientuna",
        "Phoeniks"
    ));
}

#[test]
#[ignore]
fn task_3_trade_the_wrong_way_round() {
    assert!(!is_good_trade(
        &collection(&["Newthree"]),
        "Scientuna",
        "Newthree"
    ));
}

#[test]
#[ignore]
fn task_4_no_cards_to_sort() {
    assert_eq!(remove_duplicates(&[]).len(), 0);
}

#[test]
#[ignore]
fn task_4_remove_duplicates_and_sort() {
    assert_eq!(
        remove_duplicates(&["Shazam", "Newthree", "Shazam", "Bleakachu", "Newthree"]),
        ["Bleakachu", "Newthree", "Shazam"]
    );
}

#[test]
#[ignore]
fn task_5_some_extra_cards() {
    assert_eq!(
        extra_cards(
            &collection(&["Scientuna", "Newthree", "Shazam"]),
            &collection(&["Newthree", "Phoeniks"])
        ),
        2
    );
}

#[test]
#[ignore]
fn task_5_no_extra_cards() {
    assert_eq!(
        extra_cards(
            &collection(&["Scientuna"]),
            &collection(&["Newthree", "Scientuna"])
        ),
        0
    );
}

#[test]
#[ignore]
fn task_6_total_of_several_collections() {
    assert_eq!(
        total_cards(&[
            collection(&["Scientuna", "Shazam"]),
            collection(&["Newthree", "Scientuna"]),
            collection(&[])
        ]),
        3
    );
}

#[test]
#[ignore]
fn task_6_total_of_no_collections() {
    assert_eq!(total_cards(&[]), 0);
}

#[test]
#[ignore]
fn task_7_boring_cards() {
    assert_eq!(
        boring_cards(&[
            collection(&["Shazam", "Newthree", "Scientuna", "Bleakachu"]),
            collection(&["Shazam", "Bleakachu", "Newthree"]),
            collection(&["Newthree", "Phoeniks", "Shazam"])
        ]),
        ["Newthree", "Shazam"]
    );
}

#[test]
#[ignore]
fn task_7_boring_cards_of_one_collection() {
    assert_eq!(
        boring_cards(&[collection(&["Shazam", "Newthree"])]),
        ["Newthree", "Shazam"]
    );
}

#[test]
#[ignore]
fn task_7_no_boring_cards() {
    assert_eq!(
        boring_cards(&[collection(&["Shazam"]), collection(&["Newthree"])]).len(),
        0
    );
}

#[test]
#[ignore]
fn task_7_boring_cards_of_no_collections() {
    assert_eq!(boring_cards(&[]).len(), 0);
}
