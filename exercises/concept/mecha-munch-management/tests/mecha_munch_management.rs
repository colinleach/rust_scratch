use mecha_munch_management::*;
use std::collections::HashMap;

fn cart_with(items: &[(&str, u32)]) -> HashMap<String, u32> {
    let mut cart = HashMap::new();
    for (item, quantity) in items {
        cart.insert(item.to_string(), *quantity);
    }
    cart
}

#[test]
fn task_1_add_to_an_empty_cart() {
    let mut cart = HashMap::new();
    add_items(&mut cart, &["apple", "banana", "apple"]);
    assert_eq!(cart, cart_with(&[("apple", 2), ("banana", 1)]));
}

#[test]
#[ignore]
fn task_1_add_to_a_full_cart() {
    let mut cart = cart_with(&[("banana", 3), ("apple", 2), ("orange", 1)]);
    add_items(&mut cart, &["banana", "orange", "blueberries", "banana"]);
    assert_eq!(
        cart,
        cart_with(&[
            ("banana", 5),
            ("apple", 2),
            ("orange", 2),
            ("blueberries", 1)
        ])
    );
}

#[test]
#[ignore]
fn task_1_add_nothing() {
    let mut cart = cart_with(&[("banana", 3)]);
    add_items(&mut cart, &[]);
    assert_eq!(cart, cart_with(&[("banana", 3)]));
}

#[test]
#[ignore]
fn task_2_add_missing_basics() {
    let mut cart = cart_with(&[("milk", 4), ("apple", 2)]);
    add_basics(&mut cart, &["milk", "bread", "eggs"]);
    assert_eq!(
        cart,
        cart_with(&[("milk", 4), ("apple", 2), ("bread", 1), ("eggs", 1)])
    );
}

#[test]
#[ignore]
fn task_2_add_basics_twice() {
    let mut cart = HashMap::new();
    add_basics(&mut cart, &["milk", "bread"]);
    add_basics(&mut cart, &["milk", "bread"]);
    assert_eq!(cart, cart_with(&[("milk", 1), ("bread", 1)]));
}

#[test]
#[ignore]
fn task_3_offer_for_an_item_in_the_cart() {
    let mut cart = cart_with(&[("banana", 3), ("apple", 2)]);
    apply_offer(&mut cart, "banana");
    assert_eq!(cart, cart_with(&[("banana", 6), ("apple", 2)]));
}

#[test]
#[ignore]
fn task_3_offer_for_a_new_item() {
    let mut cart = cart_with(&[("apple", 2)]);
    apply_offer(&mut cart, "banana");
    assert_eq!(cart, cart_with(&[("banana", 1), ("apple", 2)]));
}

#[test]
#[ignore]
fn task_4_group_several_products() {
    let aisles = group_by_aisle(&[
        ("apple", 2),
        ("milk", 5),
        ("banana", 2),
        ("bread", 1),
        ("kiwi", 2),
    ]);
    assert_eq!(aisles.len(), 3);
    assert_eq!(aisles[&1], ["bread"]);
    assert_eq!(aisles[&2], ["apple", "banana", "kiwi"]);
    assert_eq!(aisles[&5], ["milk"]);
}

#[test]
#[ignore]
fn task_4_group_no_products() {
    assert!(group_by_aisle(&[]).is_empty());
}

#[test]
#[ignore]
fn task_5_one_product_for_several_customers() {
    let list = picking_list(&[("apple", 2, 3), ("apple", 2, 4), ("apple", 2, 1)]);
    assert_eq!(list, HashMap::from([(2, cart_with(&[("apple", 8)]))]));
}

#[test]
#[ignore]
fn task_5_several_products_and_aisles() {
    let list = picking_list(&[
        ("apple", 2, 3),
        ("milk", 5, 1),
        ("banana", 2, 6),
        ("apple", 2, 4),
        ("milk", 5, 2),
    ]);
    assert_eq!(
        list,
        HashMap::from([
            (2, cart_with(&[("apple", 7), ("banana", 6)])),
            (5, cart_with(&[("milk", 3)])),
        ])
    );
}

#[test]
#[ignore]
fn task_5_no_orders() {
    assert!(picking_list(&[]).is_empty());
}
