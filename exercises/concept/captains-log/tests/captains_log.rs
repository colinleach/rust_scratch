use captains_log::*;
use std::collections::HashSet;

const DRAWS: usize = 5000;

fn fleet() -> Vec<String> {
    let mut ships = Vec::new();
    for number in 1..=5 {
        ships.push(format!("NCC-{number}000"));
    }
    ships
}

#[test]
fn task_1_registry_numbers_are_in_range() {
    for _ in 0..DRAWS {
        let registry = random_registry_number();
        let number = registry.strip_prefix("NCC-").expect("a prefix NCC-");
        assert_eq!(number.len(), 4, "{registry} should have four digits");
        let number: u32 = number.parse().expect("a number after the prefix");
        assert!((1000..=9999).contains(&number));
    }
}

#[test]
#[ignore]
fn task_1_registry_numbers_differ() {
    let numbers: HashSet<String> = (0..DRAWS).map(|_| random_registry_number()).collect();
    assert!(numbers.len() > 1000);
}

#[test]
#[ignore]
fn task_2_stardates_are_in_range() {
    for _ in 0..DRAWS {
        let stardate = random_stardate();
        assert!(
            (41000.0..42000.0).contains(&stardate),
            "{stardate} is out of range"
        );
    }
}

#[test]
#[ignore]
fn task_2_stardates_are_spread_out() {
    let stardates: Vec<f64> = (0..DRAWS).map(|_| random_stardate()).collect();
    assert!(stardates.iter().any(|stardate| *stardate < 41100.0));
    assert!(stardates.iter().any(|stardate| *stardate > 41900.0));
    assert!(
        stardates
            .iter()
            .any(|stardate| (stardate * 10.0).fract() != 0.0)
    );
}

#[test]
#[ignore]
fn task_3_rounded_stardates_are_in_range() {
    // Rounding gives 42000.0 only once in 20,000 draws, so many are needed to find it.
    for _ in 0..20 * DRAWS {
        let stardate = random_rounded_stardate();
        assert!(
            (41000.0..42000.0).contains(&stardate),
            "{stardate} is out of range"
        );
    }
}

#[test]
#[ignore]
fn task_3_rounded_stardates_have_one_decimal_place() {
    for _ in 0..DRAWS {
        let stardate = random_rounded_stardate();
        let digits = stardate.to_string();
        assert!(digits.len() <= 7, "{digits} has too many decimal places");
    }
}

#[test]
#[ignore]
fn task_3_rounded_stardates_are_spread_out() {
    let stardates: Vec<f64> = (0..DRAWS).map(|_| random_rounded_stardate()).collect();
    assert!(stardates.iter().any(|stardate| *stardate < 41100.0));
    assert!(stardates.iter().any(|stardate| *stardate > 41900.0));
}

#[test]
#[ignore]
fn task_3_rounded_stardates_are_not_whole_numbers_only() {
    assert!((0..DRAWS).any(|_| random_rounded_stardate().fract() != 0.0));
}

#[test]
#[ignore]
fn task_4_every_planet_class_turns_up() {
    let classes: HashSet<char> = (0..DRAWS).map(|_| random_planet_class()).collect();
    assert_eq!(classes, HashSet::from(PLANET_CLASSES));
}

#[test]
#[ignore]
fn task_5_pick_no_starships() {
    assert_eq!(pick_starships(&fleet(), 0).len(), 0);
}

#[test]
#[ignore]
fn task_5_starships_are_different_ones_from_the_fleet() {
    let fleet = fleet();
    for _ in 0..DRAWS {
        let picked = pick_starships(&fleet, 3);
        assert_eq!(picked.len(), 3);
        assert!(picked.iter().all(|starship| fleet.contains(starship)));
        let different: HashSet<&String> = picked.iter().collect();
        assert_eq!(different.len(), 3, "{picked:?} has duplicates");
    }
}

#[test]
#[ignore]
fn task_5_every_starship_gets_its_turn() {
    let fleet = fleet();
    let picked: HashSet<String> = (0..DRAWS).flat_map(|_| pick_starships(&fleet, 2)).collect();
    assert_eq!(picked.len(), 5);
}

#[test]
#[ignore]
fn task_5_pick_the_whole_fleet() {
    let mut picked = pick_starships(&fleet(), 5);
    picked.sort();
    assert_eq!(picked, fleet());
}
