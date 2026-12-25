use blorkemon_cards::*;

fn card(monster: &str, power: u32, shiny: bool) -> Card {
    Card {
        monster: monster.to_string(),
        power,
        shiny,
    }
}

fn monsters(cards: &[Card]) -> Vec<&str> {
    cards.iter().map(|card| card.monster.as_str()).collect()
}

#[test]
fn task_1_more_power() {
    assert_eq!(
        compare_power(&card("Newthree", 120, false), &card("Scientuna", 6, true)),
        std::cmp::Ordering::Greater
    );
}

#[test]
#[ignore]
fn task_1_less_power() {
    assert_eq!(
        compare_power(&card("Scientuna", 6, true), &card("Newthree", 120, false)),
        std::cmp::Ordering::Less
    );
}

#[test]
#[ignore]
fn task_1_equal_power() {
    assert_eq!(
        compare_power(&card("Bleakachu", 50, true), &card("Shazam", 50, false)),
        std::cmp::Ordering::Equal
    );
}

#[test]
#[ignore]
fn task_2_sort_by_monster() {
    let mut cards = [
        card("Scientuna", 6, true),
        card("Bleakachu", 50, false),
        card("Newthree", 120, false),
    ];
    sort_by_monster(&mut cards);
    assert_eq!(monsters(&cards), ["Bleakachu", "Newthree", "Scientuna"]);
}

#[test]
#[ignore]
fn task_3_shiny_cards_are_cooler() {
    let mut cards = [card("Newthree", 120, false), card("Scientuna", 6, true)];
    sort_by_coolness(&mut cards);
    assert_eq!(monsters(&cards), ["Scientuna", "Newthree"]);
}

#[test]
#[ignore]
fn task_3_powerful_cards_are_cooler() {
    let mut cards = [
        card("Phoeniks", 30, false),
        card("Bleakachu", 50, true),
        card("Newthree", 120, false),
        card("Shazam", 100, true),
    ];
    sort_by_coolness(&mut cards);
    assert_eq!(
        monsters(&cards),
        ["Shazam", "Bleakachu", "Newthree", "Phoeniks"]
    );
}

#[test]
#[ignore]
fn task_3_equally_cool_cards_stay_in_order() {
    let mut cards = [
        card("Shazam", 50, true),
        card("Newthree", 60, true),
        card("Bleakachu", 50, true),
    ];
    sort_by_coolness(&mut cards);
    assert_eq!(monsters(&cards), ["Newthree", "Shazam", "Bleakachu"]);
}

#[test]
#[ignore]
fn task_4_first_card_wins() {
    assert_eq!(
        expected_winner(&card("Newthree", 120, false), &card("Scientuna", 6, true)),
        "Newthree"
    );
}

#[test]
#[ignore]
fn task_4_second_card_wins() {
    assert_eq!(
        expected_winner(&card("Scientuna", 6, true), &card("Newthree", 120, false)),
        "Newthree"
    );
}

#[test]
#[ignore]
fn task_4_shiny_card_wins() {
    assert_eq!(
        expected_winner(&card("Shazam", 50, false), &card("Bleakachu", 50, true)),
        "Bleakachu"
    );
}

#[test]
#[ignore]
fn task_4_first_shiny_card_wins() {
    assert_eq!(
        expected_winner(&card("Bleakachu", 50, true), &card("Shazam", 50, false)),
        "Bleakachu"
    );
}

#[test]
#[ignore]
fn task_4_too_close_to_call() {
    assert_eq!(
        expected_winner(&card("Shazam", 50, true), &card("Bleakachu", 50, true)),
        "too close to call"
    );
}

#[test]
#[ignore]
fn task_5_rarest_of_all() {
    assert_eq!(
        rarest(&[Rarity::Rare, Rarity::Legendary, Rarity::Common]),
        Some(Rarity::Legendary)
    );
}

#[test]
#[ignore]
fn task_5_rarest_without_a_legendary_one() {
    assert_eq!(
        rarest(&[Rarity::Common, Rarity::Rare, Rarity::Uncommon]),
        Some(Rarity::Rare)
    );
}

#[test]
#[ignore]
fn task_5_rarest_of_none() {
    assert_eq!(rarest(&[]), None);
}

#[test]
#[ignore]
fn task_6_sort_prices() {
    let mut prices = [2.5, 0.25, 100.0, 9.99, 0.5];
    sort_prices(&mut prices);
    assert_eq!(prices, [0.25, 0.5, 2.5, 9.99, 100.0]);
}
