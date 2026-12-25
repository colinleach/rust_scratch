use std::sync::mpsc;
use std::thread;

const LIMIT: u32 = 1000;

pub fn hoist(weight: u32) -> u32 {
    if weight > LIMIT {
        panic!("the rope has snapped");
    }
    weight
}

pub fn weigh_crate(items: &[u32]) -> u32 {
    items.iter().sum()
}

pub fn weigh_all(crates: Vec<Vec<u32>>) -> Vec<u32> {
    let handles: Vec<_> = crates
        .into_iter()
        .map(|items| thread::spawn(move || weigh_crate(&items)))
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect()
}

pub fn try_hoist(weight: u32) -> Option<u32> {
    let handle = thread::spawn(move || hoist(weight));
    handle.join().ok()
}

pub fn weigh_ships(first: &[u32], second: &[u32]) -> (u32, u32) {
    thread::scope(|scope| {
        let first = scope.spawn(|| weigh_crate(first));
        let second = scope.spawn(|| weigh_crate(second));
        (first.join().unwrap(), second.join().unwrap())
    })
}

pub fn load_cargo(crates: Vec<Vec<u32>>) -> u32 {
    let (sender, receiver) = mpsc::channel();
    for items in crates {
        let sender = sender.clone();
        thread::spawn(move || sender.send(weigh_crate(&items)).unwrap());
    }
    drop(sender);
    receiver.iter().sum()
}
