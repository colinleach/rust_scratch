use treasure_chest::*;

#[test]
fn task_1_look_into_a_chest() {
    let chest = TreasureChest::new("sesame", 100);
    assert_eq!(chest.peek("sesame"), Some(&100));
    assert_eq!(chest.peek("sesame"), Some(&100));
}

#[test]
#[ignore]
fn task_1_look_with_the_wrong_password() {
    let chest = TreasureChest::new("sesame", 100);
    assert_eq!(chest.peek("poppy"), None);
}

#[test]
#[ignore]
fn task_1_look_at_another_type_of_treasure() {
    let chest = TreasureChest::new("abc", vec!["ruby", "opal"]);
    assert_eq!(chest.peek("abc"), Some(&vec!["ruby", "opal"]));
}

#[test]
#[ignore]
fn task_2_open_a_chest() {
    assert_eq!(
        TreasureChest::new("sesame", "gold".to_string()).open("sesame"),
        Some("gold".to_string())
    );
}

#[test]
#[ignore]
fn task_2_open_with_the_wrong_password() {
    assert_eq!(
        TreasureChest::new("sesame", "gold".to_string()).open("Sesame"),
        None
    );
}

#[test]
#[ignore]
fn task_2_open_a_chest_with_a_treasure_that_can_only_move() {
    struct Crown;
    let chest = TreasureChest::new("king", Crown);
    assert!(chest.open("king").is_some());
}

#[test]
#[ignore]
fn task_3_add_a_treasure() {
    assert_eq!(
        TreasureChest::new("sesame", "gold")
            .add_treasure(7)
            .open("sesame"),
        Some(("gold", 7))
    );
}

#[test]
#[ignore]
fn task_3_add_two_treasures() {
    assert_eq!(
        TreasureChest::new("sesame", 'a')
            .add_treasure(2.5)
            .add_treasure("silver")
            .open("sesame"),
        Some((('a', 2.5), "silver"))
    );
}

#[test]
#[ignore]
fn task_4_count_opened_chests() {
    let chests = [
        TreasureChest::new("sesame", 1),
        TreasureChest::new("poppy", 2),
        TreasureChest::new("sesame", 3),
    ];
    assert_eq!(count_opened(&chests, "sesame"), 2);
    assert_eq!(count_opened(&chests, "poppy"), 1);
    assert_eq!(count_opened(&chests, "linseed"), 0);
}

#[test]
#[ignore]
fn task_4_count_no_chests() {
    let chests: [TreasureChest<bool>; 0] = [];
    assert_eq!(count_opened(&chests, "sesame"), 0);
}

#[test]
#[ignore]
fn task_5_trade_a_jewel_for_coins() {
    let jewel = TreasureChest::new("sesame", "ruby".to_string());
    let coins = TreasureChest::new("poppy", 250);
    let (first, second) = trade_jewel(jewel, coins);
    assert_eq!(first.peek("sesame"), Some(&250));
    assert_eq!(first.peek("poppy"), None);
    assert_eq!(second.peek("poppy"), Some(&"ruby".to_string()));
}
