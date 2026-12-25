pub struct Lucas {
    // TODO: add the fields that the iterator needs
}

pub fn lucas_numbers() -> Lucas {
    todo!("start the series")
}

impl Iterator for Lucas {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        todo!("return the next Lucas number")
    }
}

pub fn first_numbers(count: usize) -> Vec<u64> {
    todo!("return the first {count} Lucas numbers")
}

pub fn numbers_up_to(limit: u64) -> Vec<u64> {
    todo!("return the Lucas numbers up to {limit}")
}

pub struct Halving {
    // TODO: add the fields that the iterator needs
}

impl Halving {
    pub fn new(start: u64) -> Self {
        todo!("start with {start}")
    }
}

impl Iterator for Halving {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        todo!("return the next number")
    }
}
