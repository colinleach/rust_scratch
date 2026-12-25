use rand::RngExt;
use rand::seq::IndexedRandom;
pub const PLANET_CLASSES: [char; 10] = ['D', 'H', 'J', 'K', 'L', 'M', 'N', 'R', 'T', 'Y'];

pub fn random_registry_number() -> String {
    let number = rand::rng().random_range(1000..=9999);
    format!("NCC-{number}")
}

pub fn random_stardate() -> f64 {
    rand::rng().random_range(41000.0..42000.0)
}

pub fn random_rounded_stardate() -> f64 {
    let tenths: u32 = rand::rng().random_range(410_000..420_000);
    f64::from(tenths) / 10.0
}

pub fn random_planet_class() -> char {
    let index = rand::rng().random_range(0..PLANET_CLASSES.len());
    PLANET_CLASSES[index]
}

pub fn pick_starships(starships: &[String], count: usize) -> Vec<String> {
    let mut picked = Vec::new();
    for starship in starships.sample(&mut rand::rng(), count) {
        picked.push(starship.clone());
    }
    picked
}
