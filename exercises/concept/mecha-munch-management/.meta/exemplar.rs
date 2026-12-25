use std::collections::HashMap;

pub fn add_items(cart: &mut HashMap<String, u32>, items: &[&str]) {
    for item in items {
        *cart.entry(item.to_string()).or_insert(0) += 1;
    }
}

pub fn add_basics(cart: &mut HashMap<String, u32>, basics: &[&str]) {
    for item in basics {
        cart.entry(item.to_string()).or_insert(1);
    }
}

pub fn apply_offer(cart: &mut HashMap<String, u32>, item: &str) {
    cart.entry(item.to_string())
        .and_modify(|quantity| *quantity *= 2)
        .or_insert(1);
}

pub fn group_by_aisle(products: &[(&str, u32)]) -> HashMap<u32, Vec<String>> {
    let mut aisles: HashMap<u32, Vec<String>> = HashMap::new();
    for (name, aisle) in products {
        aisles.entry(*aisle).or_default().push(name.to_string());
    }
    aisles
}

pub fn picking_list(orders: &[(&str, u32, u32)]) -> HashMap<u32, HashMap<String, u32>> {
    let mut list: HashMap<u32, HashMap<String, u32>> = HashMap::new();
    for (name, aisle, quantity) in orders {
        let products = list.entry(*aisle).or_default();
        *products.entry(name.to_string()).or_insert(0) += quantity;
    }
    list
}
