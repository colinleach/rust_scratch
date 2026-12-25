use std::collections::HashSet;

pub fn new_collection(card: &str) -> HashSet<String> {
    HashSet::from([card.to_string()])
}

pub fn add_card(collection: &mut HashSet<String>, card: &str) -> bool {
    collection.insert(card.to_string())
}

pub fn is_good_trade(collection: &HashSet<String>, my_card: &str, their_card: &str) -> bool {
    collection.contains(my_card) && !collection.contains(their_card)
}

pub fn remove_duplicates(cards: &[&str]) -> Vec<String> {
    let unique: HashSet<String> = cards.iter().map(|card| card.to_string()).collect();
    let mut sorted: Vec<String> = unique.iter().cloned().collect();
    sorted.sort();
    sorted
}

pub fn extra_cards(mine: &HashSet<String>, theirs: &HashSet<String>) -> usize {
    mine.difference(theirs).count()
}

pub fn total_cards(collections: &[HashSet<String>]) -> usize {
    let mut all = HashSet::new();
    for collection in collections {
        for card in collection {
            all.insert(card);
        }
    }
    all.len()
}

pub fn boring_cards(collections: &[HashSet<String>]) -> Vec<String> {
    if collections.is_empty() {
        return Vec::new();
    }
    let mut boring: Vec<String> = collections[0]
        .iter()
        .filter(|card| {
            collections
                .iter()
                .all(|collection| collection.contains(*card))
        })
        .cloned()
        .collect();
    boring.sort();
    boring
}
