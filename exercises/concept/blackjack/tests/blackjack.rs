use blackjack::*;

#[test]
fn task_1_value_of_ace() {
    assert_eq!(card_value("ace"), 11);
}

#[test]
#[ignore]
fn task_1_value_of_two() {
    assert_eq!(card_value("two"), 2);
}

#[test]
#[ignore]
fn task_1_value_of_three() {
    assert_eq!(card_value("three"), 3);
}

#[test]
#[ignore]
fn task_1_value_of_four() {
    assert_eq!(card_value("four"), 4);
}

#[test]
#[ignore]
fn task_1_value_of_five() {
    assert_eq!(card_value("five"), 5);
}

#[test]
#[ignore]
fn task_1_value_of_six() {
    assert_eq!(card_value("six"), 6);
}

#[test]
#[ignore]
fn task_1_value_of_seven() {
    assert_eq!(card_value("seven"), 7);
}

#[test]
#[ignore]
fn task_1_value_of_eight() {
    assert_eq!(card_value("eight"), 8);
}

#[test]
#[ignore]
fn task_1_value_of_nine() {
    assert_eq!(card_value("nine"), 9);
}

#[test]
#[ignore]
fn task_1_value_of_ten() {
    assert_eq!(card_value("ten"), 10);
}

#[test]
#[ignore]
fn task_1_value_of_jack() {
    assert_eq!(card_value("jack"), 10);
}

#[test]
#[ignore]
fn task_1_value_of_queen() {
    assert_eq!(card_value("queen"), 10);
}

#[test]
#[ignore]
fn task_1_value_of_king() {
    assert_eq!(card_value("king"), 10);
}

#[test]
#[ignore]
fn task_1_value_of_another_card() {
    assert_eq!(card_value("joker"), 0);
}

#[test]
#[ignore]
fn task_2_name_of_22() {
    assert_eq!(hand_name(22), "pair of aces");
}

#[test]
#[ignore]
fn task_2_name_of_21() {
    assert_eq!(hand_name(21), "blackjack");
}

#[test]
#[ignore]
fn task_2_name_of_20() {
    assert_eq!(hand_name(20), "strong");
}

#[test]
#[ignore]
fn task_2_name_of_17() {
    assert_eq!(hand_name(17), "strong");
}

#[test]
#[ignore]
fn task_2_name_of_16() {
    assert_eq!(hand_name(16), "medium");
}

#[test]
#[ignore]
fn task_2_name_of_12() {
    assert_eq!(hand_name(12), "medium");
}

#[test]
#[ignore]
fn task_2_name_of_11() {
    assert_eq!(hand_name(11), "weak");
}

#[test]
#[ignore]
fn task_2_name_of_4() {
    assert_eq!(hand_name(4), "weak");
}

#[test]
#[ignore]
fn task_3_pair_of_aces() {
    assert_eq!(first_turn("ace", "ace", "ace"), "P");
}

#[test]
#[ignore]
fn task_3_pair_of_aces_against_a_low_card() {
    assert_eq!(first_turn("ace", "ace", "two"), "P");
}

#[test]
#[ignore]
fn task_3_blackjack_against_a_nine() {
    assert_eq!(first_turn("ace", "king", "nine"), "W");
}

#[test]
#[ignore]
fn task_3_blackjack_against_a_ten() {
    assert_eq!(first_turn("queen", "ace", "ten"), "S");
}

#[test]
#[ignore]
fn task_3_blackjack_against_an_ace() {
    assert_eq!(first_turn("ace", "jack", "ace"), "S");
}

#[test]
#[ignore]
fn task_3_strong_against_an_ace() {
    assert_eq!(first_turn("ten", "seven", "ace"), "S");
}

#[test]
#[ignore]
fn task_3_strong_against_a_low_card() {
    assert_eq!(first_turn("king", "queen", "two"), "S");
}

#[test]
#[ignore]
fn task_3_medium_against_a_six() {
    assert_eq!(first_turn("ten", "two", "six"), "S");
}

#[test]
#[ignore]
fn task_3_medium_against_a_seven() {
    assert_eq!(first_turn("ten", "six", "seven"), "H");
}

#[test]
#[ignore]
fn task_3_weak_against_a_low_card() {
    assert_eq!(first_turn("two", "nine", "two"), "H");
}

#[test]
#[ignore]
fn task_3_weak_against_an_ace() {
    assert_eq!(first_turn("two", "three", "ace"), "H");
}
