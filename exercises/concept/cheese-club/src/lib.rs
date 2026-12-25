pub fn is_emphatic(ratings: &[u32]) -> bool {
    todo!("are all the ratings in {ratings:?} either 1 or 5?")
}

pub fn to_binary(ratings: &[u32]) -> Vec<u32> {
    todo!("turn {ratings:?} into binary ratings")
}

pub fn average_rating(ratings: &[u32]) -> f64 {
    todo!("return the average of {ratings:?}")
}

pub fn emphatic_customers(customers: &[(&str, Vec<u32>)]) -> Vec<String> {
    todo!("return the names of the emphatic customers in {customers:?}")
}

pub fn ranking(cheeses: &[&str]) -> Vec<String> {
    todo!("number the cheeses {cheeses:?}")
}

pub fn deliveries(customers: &[&str], cheeses: &[&str]) -> Vec<String> {
    todo!("pair the customers {customers:?} with the cheeses {cheeses:?}")
}
