use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub monster: String,
    pub power: u32,
    pub shiny: bool,
}

pub fn compare_power(first: &Card, second: &Card) -> Ordering {
    first.power.cmp(&second.power)
}

pub fn sort_by_monster(cards: &mut [Card]) {
    cards.sort_by(|a, b| a.monster.cmp(&b.monster));
}

pub fn sort_by_coolness(cards: &mut [Card]) {
    cards.sort_by(|a, b| b.shiny.cmp(&a.shiny).then_with(|| b.power.cmp(&a.power)));
}

pub fn expected_winner(first: &Card, second: &Card) -> String {
    let ordering = compare_power(first, second).then_with(|| first.shiny.cmp(&second.shiny));
    match ordering {
        Ordering::Greater => first.monster.clone(),
        Ordering::Less => second.monster.clone(),
        Ordering::Equal => "too close to call".to_string(),
    }
}

pub fn rarest(rarities: &[Rarity]) -> Option<Rarity> {
    rarities.iter().copied().max()
}

pub fn sort_prices(prices: &mut [f64]) {
    prices.sort_by(|a, b| a.total_cmp(b));
}
