use std::collections::HashMap;

pub fn units() -> HashMap<String, u32> {
    todo!("return the units with their quantities")
}

pub fn quantity(bill: &HashMap<String, u32>, item: &str) -> u32 {
    todo!("return the quantity of {item} on the bill {bill:?}")
}

pub fn add_item(
    bill: &mut HashMap<String, u32>,
    units: &HashMap<String, u32>,
    item: &str,
    unit: &str,
) -> bool {
    todo!("add a {unit} of {item} to {bill:?}, using {units:?}")
}

pub fn remove_item(
    bill: &mut HashMap<String, u32>,
    units: &HashMap<String, u32>,
    item: &str,
    unit: &str,
) -> bool {
    todo!("remove a {unit} of {item} from {bill:?}, using {units:?}")
}

pub fn receipt(bill: &HashMap<String, u32>) -> Vec<String> {
    todo!("return the lines of the receipt for {bill:?}")
}
