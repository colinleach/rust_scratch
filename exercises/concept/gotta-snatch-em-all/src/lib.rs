use std::collections::HashSet;

pub fn new_collection(card: &str) -> HashSet<String> {
    todo!("return a collection with only {card}")
}

pub fn add_card(collection: &mut HashSet<String>, card: &str) -> bool {
    todo!("add {card} to {collection:?}")
}

pub fn is_good_trade(collection: &HashSet<String>, my_card: &str, their_card: &str) -> bool {
    todo!("with {collection:?}, is it good to trade {my_card} for {their_card}?")
}

pub fn remove_duplicates(cards: &[&str]) -> Vec<String> {
    todo!("return each of {cards:?} once, sorted")
}

pub fn extra_cards(mine: &HashSet<String>, theirs: &HashSet<String>) -> usize {
    todo!("count the cards in {mine:?} that are not in {theirs:?}")
}

pub fn total_cards(collections: &[HashSet<String>]) -> usize {
    todo!("count the different cards in {collections:?}")
}

pub fn boring_cards(collections: &[HashSet<String>]) -> Vec<String> {
    todo!("return the cards that are in all of {collections:?}")
}
