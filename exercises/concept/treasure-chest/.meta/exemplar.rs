pub struct TreasureChest<T> {
    pub password: String,
    pub treasure: T,
}

impl<T> TreasureChest<T> {
    pub fn new(password: &str, treasure: T) -> Self {
        Self {
            password: password.to_string(),
            treasure,
        }
    }

    pub fn peek(&self, password: &str) -> Option<&T> {
        if self.password == password {
            Some(&self.treasure)
        } else {
            None
        }
    }

    pub fn open(self, password: &str) -> Option<T> {
        if self.password == password {
            Some(self.treasure)
        } else {
            None
        }
    }

    pub fn add_treasure<U>(self, extra: U) -> TreasureChest<(T, U)> {
        TreasureChest {
            password: self.password,
            treasure: (self.treasure, extra),
        }
    }
}

pub fn count_opened<T>(chests: &[TreasureChest<T>], password: &str) -> usize {
    let mut count = 0;
    for chest in chests {
        if chest.peek(password).is_some() {
            count += 1;
        }
    }
    count
}

fn swap_treasures<A, B>(
    first: TreasureChest<A>,
    second: TreasureChest<B>,
) -> (TreasureChest<B>, TreasureChest<A>) {
    (
        TreasureChest {
            password: first.password,
            treasure: second.treasure,
        },
        TreasureChest {
            password: second.password,
            treasure: first.treasure,
        },
    )
}

pub fn trade_jewel(
    jewel: TreasureChest<String>,
    coins: TreasureChest<u32>,
) -> (TreasureChest<u32>, TreasureChest<String>) {
    swap_treasures(jewel, coins)
}
