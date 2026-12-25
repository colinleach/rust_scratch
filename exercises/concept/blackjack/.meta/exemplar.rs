pub fn card_value(card: &str) -> u32 {
    match card {
        "ace" => 11,
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "five" => 5,
        "six" => 6,
        "seven" => 7,
        "eight" => 8,
        "nine" => 9,
        "ten" | "jack" | "queen" | "king" => 10,
        _ => 0,
    }
}

pub fn hand_name(total: u32) -> &'static str {
    match total {
        0..=11 => "weak",
        12..=16 => "medium",
        17..=20 => "strong",
        21 => "blackjack",
        _ => "pair of aces",
    }
}

pub fn first_turn(card1: &str, card2: &str, dealer_card: &str) -> &'static str {
    let dealer_value = card_value(dealer_card);
    match hand_name(card_value(card1) + card_value(card2)) {
        "pair of aces" => "P",
        "blackjack" if dealer_value < 10 => "W",
        "medium" if dealer_value >= 7 => "H",
        "weak" => "H",
        _ => "S",
    }
}
