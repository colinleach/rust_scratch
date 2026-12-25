pub struct TreasureChest<T> {
    pub password: String,
    pub treasure: T,
}

impl<T> TreasureChest<T> {
    // Nothing is known about a treasure of type `T`, so the messages below can show only its size.
    pub fn new(password: &str, treasure: T) -> Self {
        todo!(
            "make a chest with the password {password} and a treasure of {} bytes",
            size_of_val(&treasure)
        )
    }

    pub fn peek(&self, password: &str) -> Option<&T> {
        todo!("look into the chest with the password {password}")
    }

    pub fn open(self, password: &str) -> Option<T> {
        todo!("open the chest with the password {password}")
    }

    pub fn add_treasure<U>(self, extra: U) -> TreasureChest<(T, U)> {
        todo!(
            "add an extra treasure of {} bytes to the chest",
            size_of_val(&extra)
        )
    }
}

pub fn count_opened<T>(chests: &[TreasureChest<T>], password: &str) -> usize {
    todo!("try the password {password} on {} chests", chests.len())
}

// TODO: write the generic function `swap_treasures`

pub fn trade_jewel(
    jewel: TreasureChest<String>,
    coins: TreasureChest<u32>,
) -> (TreasureChest<u32>, TreasureChest<String>) {
    todo!(
        "swap the {} and the {} coins",
        jewel.treasure,
        coins.treasure
    )
}
