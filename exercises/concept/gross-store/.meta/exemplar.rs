use std::collections::HashMap;

pub fn units() -> HashMap<String, u32> {
    HashMap::from([
        ("quarter_of_a_dozen".to_string(), 3),
        ("half_of_a_dozen".to_string(), 6),
        ("dozen".to_string(), 12),
        ("small_gross".to_string(), 120),
        ("gross".to_string(), 144),
        ("great_gross".to_string(), 1728),
    ])
}

pub fn quantity(bill: &HashMap<String, u32>, item: &str) -> u32 {
    bill.get(item).copied().unwrap_or(0)
}

pub fn add_item(
    bill: &mut HashMap<String, u32>,
    units: &HashMap<String, u32>,
    item: &str,
    unit: &str,
) -> bool {
    let Some(amount) = units.get(unit) else {
        return false;
    };
    bill.insert(item.to_string(), quantity(bill, item) + amount);
    true
}

pub fn remove_item(
    bill: &mut HashMap<String, u32>,
    units: &HashMap<String, u32>,
    item: &str,
    unit: &str,
) -> bool {
    let (Some(old), Some(amount)) = (bill.get(item).copied(), units.get(unit).copied()) else {
        return false;
    };
    if old < amount {
        return false;
    }
    if old == amount {
        bill.remove(item);
    } else {
        bill.insert(item.to_string(), old - amount);
    }
    true
}

pub fn receipt(bill: &HashMap<String, u32>) -> Vec<String> {
    let mut lines = Vec::new();
    for (item, quantity) in bill {
        lines.push(format!("{item}: {quantity}"));
    }
    lines.sort();
    lines
}
