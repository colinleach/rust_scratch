pub fn is_emphatic(ratings: &[u32]) -> bool {
    ratings.iter().all(|rating| *rating == 1 || *rating == 5)
}

pub fn to_binary(ratings: &[u32]) -> Vec<u32> {
    ratings
        .iter()
        .map(|rating| if *rating == 5 { 1 } else { 0 })
        .collect()
}

pub fn average_rating(ratings: &[u32]) -> f64 {
    if ratings.is_empty() {
        return 0.0;
    }
    let total: u32 = ratings.iter().sum();
    total as f64 / ratings.len() as f64
}

pub fn emphatic_customers(customers: &[(&str, Vec<u32>)]) -> Vec<String> {
    customers
        .iter()
        .filter(|(_, ratings)| is_emphatic(ratings))
        .map(|(name, _)| name.to_string())
        .collect()
}

pub fn ranking(cheeses: &[&str]) -> Vec<String> {
    cheeses
        .iter()
        .enumerate()
        .map(|(position, cheese)| format!("{}. {cheese}", position + 1))
        .collect()
}

pub fn deliveries(customers: &[&str], cheeses: &[&str]) -> Vec<String> {
    customers
        .iter()
        .zip(cheeses)
        .map(|(customer, cheese)| format!("{customer} gets {cheese}"))
        .collect()
}
