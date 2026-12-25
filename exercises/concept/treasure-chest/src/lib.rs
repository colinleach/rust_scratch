pub struct TreasureChest<T> {
    pub password: String,
    pub treasure: T,
}

impl<T> TreasureChest<T> {
    pub fn new(password: &str, treasure: T) -> Self {
        todo!(
            "make a chest with the password {password} and {} bytes of treasure",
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
            "add {} bytes of extra treasure to the chest",
            size_of_val(&extra)
        )
    }
}

pub fn count_opened<T>(chests: &[TreasureChest<T>], password: &str) -> usize {
    todo!("try the password {password} on {} chests", chests.len())
}

pub fn swap_treasures<A, B>(
    first: TreasureChest<A>,
    second: TreasureChest<B>,
) -> (TreasureChest<B>, TreasureChest<A>) {
    todo!(
        "swap the treasures of {} and {}",
        first.password,
        second.password
    )
}
