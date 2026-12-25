use std::cmp::Ordering;

// TODO: derive the traits that `Rarity` needs to be compared
#[derive(Debug, Clone, Copy, PartialEq)]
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
    todo!("compare the power of {first:?} and {second:?}")
}

pub fn sort_by_monster(cards: &mut [Card]) {
    todo!("sort {cards:?} by the names of the monsters")
}

pub fn sort_by_coolness(cards: &mut [Card]) {
    todo!("sort {cards:?}, with the coolest cards first")
}

pub fn expected_winner(first: &Card, second: &Card) -> String {
    todo!("choose between {first:?} and {second:?}")
}

pub fn rarest(rarities: &[Rarity]) -> Option<Rarity> {
    todo!("return the highest of {rarities:?}")
}

pub fn sort_prices(prices: &mut [f64]) {
    todo!("sort {prices:?}")
}
