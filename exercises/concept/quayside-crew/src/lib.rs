const LIMIT: u32 = 1000;

pub fn hoist(weight: u32) -> u32 {
    if weight > LIMIT {
        panic!("the rope has snapped");
    }
    weight
}

pub fn weigh_crate(items: &[u32]) -> u32 {
    todo!("return the weight of all of {items:?}")
}

pub fn weigh_all(crates: Vec<Vec<u32>>) -> Vec<u32> {
    todo!("weigh each of {crates:?} in a thread")
}

pub fn try_hoist(weight: u32) -> Option<u32> {
    todo!("hoist {weight} in a thread")
}

pub fn weigh_ships(first: &[u32], second: &[u32]) -> (u32, u32) {
    todo!("weigh {first:?} and {second:?} in two threads")
}

pub fn load_cargo(crates: Vec<Vec<u32>>) -> u32 {
    todo!("load {crates:?}, with a channel for the weights")
}
