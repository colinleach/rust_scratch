use gross_store::*;
use std::collections::HashMap;

fn bill_with(items: &[(&str, u32)]) -> HashMap<String, u32> {
    let mut bill = HashMap::new();
    for (item, quantity) in items {
        bill.insert(item.to_string(), *quantity);
    }
    bill
}

#[test]
fn task_1_all_units() {
    assert_eq!(
        units(),
        bill_with(&[
            ("quarter_of_a_dozen", 3),
            ("half_of_a_dozen", 6),
            ("dozen", 12),
            ("small_gross", 120),
            ("gross", 144),
            ("great_gross", 1728)
        ])
    );
}

#[test]
#[ignore]
fn task_2_quantity_of_an_item() {
    assert_eq!(
        quantity(&bill_with(&[("carrot", 12), ("grapes", 3)]), "carrot"),
        12
    );
}

#[test]
#[ignore]
fn task_2_quantity_of_a_missing_item() {
    assert_eq!(quantity(&bill_with(&[("carrot", 12)]), "onion"), 0);
}

#[test]
#[ignore]
fn task_3_add_a_new_item() {
    let mut bill = HashMap::new();
    assert!(add_item(&mut bill, &units(), "carrot", "dozen"));
    assert_eq!(bill, bill_with(&[("carrot", 12)]));
}

#[test]
#[ignore]
fn task_3_add_to_an_item() {
    let mut bill = bill_with(&[("carrot", 12), ("peas", 6)]);
    assert!(add_item(&mut bill, &units(), "carrot", "gross"));
    assert_eq!(bill, bill_with(&[("carrot", 156), ("peas", 6)]));
}

#[test]
#[ignore]
fn task_3_add_an_unknown_unit() {
    let mut bill = bill_with(&[("carrot", 12)]);
    assert!(!add_item(&mut bill, &units(), "carrot", "bucket"));
    assert!(!add_item(&mut bill, &units(), "peas", "bucket"));
    assert_eq!(bill, bill_with(&[("carrot", 12)]));
}

#[test]
#[ignore]
fn task_4_remove_a_part_of_an_item() {
    let mut bill = bill_with(&[("carrot", 13), ("peas", 6)]);
    assert!(remove_item(&mut bill, &units(), "carrot", "dozen"));
    assert_eq!(bill, bill_with(&[("carrot", 1), ("peas", 6)]));
}

#[test]
#[ignore]
fn task_4_remove_all_of_an_item() {
    let mut bill = bill_with(&[("carrot", 12), ("peas", 6)]);
    assert!(remove_item(&mut bill, &units(), "carrot", "dozen"));
    assert_eq!(bill, bill_with(&[("peas", 6)]));
}

#[test]
#[ignore]
fn task_4_remove_too_much() {
    let mut bill = bill_with(&[("carrot", 12)]);
    assert!(!remove_item(&mut bill, &units(), "carrot", "gross"));
    assert_eq!(bill, bill_with(&[("carrot", 12)]));
}

#[test]
#[ignore]
fn task_4_remove_a_missing_item() {
    let mut bill = bill_with(&[("carrot", 12)]);
    assert!(!remove_item(&mut bill, &units(), "peas", "dozen"));
    assert_eq!(bill, bill_with(&[("carrot", 12)]));
}

#[test]
#[ignore]
fn task_4_remove_an_unknown_unit() {
    let mut bill = bill_with(&[("carrot", 12)]);
    assert!(!remove_item(&mut bill, &units(), "carrot", "bucket"));
    assert_eq!(bill, bill_with(&[("carrot", 12)]));
}

#[test]
#[ignore]
fn task_5_receipt() {
    assert_eq!(
        receipt(&bill_with(&[
            ("peas", 6),
            ("carrot", 12),
            ("onion", 144),
            ("apple", 3)
        ])),
        ["apple: 3", "carrot: 12", "onion: 144", "peas: 6"]
    );
}

#[test]
#[ignore]
fn task_5_receipt_of_an_empty_bill() {
    assert_eq!(receipt(&HashMap::new()).len(), 0);
}
