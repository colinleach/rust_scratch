pub struct Lucas {
    current: u64,
    following: u64,
}

pub fn lucas_numbers() -> Lucas {
    Lucas {
        current: 2,
        following: 1,
    }
}

impl Iterator for Lucas {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let value = self.current;
        self.current = self.following;
        self.following += value;
        Some(value)
    }
}

pub fn first_numbers(count: usize) -> Vec<u64> {
    lucas_numbers().take(count).collect()
}

pub fn numbers_up_to(limit: u64) -> Vec<u64> {
    lucas_numbers()
        .take_while(|number| *number <= limit)
        .collect()
}

pub struct Halving {
    number: u64,
}

impl Halving {
    pub fn new(start: u64) -> Self {
        Self { number: start }
    }
}

impl Iterator for Halving {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        if self.number == 0 {
            return None;
        }
        let value = self.number;
        self.number /= 2;
        Some(value)
    }
}
