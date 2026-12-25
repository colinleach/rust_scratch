use std::collections::HashMap;

pub fn add_items(cart: &mut HashMap<String, u32>, items: &[&str]) {
    todo!("add {items:?} to {cart:?}")
}

pub fn add_basics(cart: &mut HashMap<String, u32>, basics: &[&str]) {
    todo!("add {basics:?} to {cart:?} where they are missing")
}

pub fn apply_offer(cart: &mut HashMap<String, u32>, item: &str) {
    todo!("apply the offer for {item} to {cart:?}")
}

pub fn group_by_aisle(products: &[(&str, u32)]) -> HashMap<u32, Vec<String>> {
    todo!("group {products:?} by aisle")
}

pub fn picking_list(orders: &[(&str, u32, u32)]) -> HashMap<u32, HashMap<String, u32>> {
    todo!("make a picking list for {orders:?}")
}
