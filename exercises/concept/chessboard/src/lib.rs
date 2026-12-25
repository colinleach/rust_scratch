use std::ops::RangeInclusive;

pub fn rank_range() -> RangeInclusive<u32> {
    todo!("return the range of the ranks")
}

pub fn file_range() -> RangeInclusive<char> {
    todo!("return the range of the files")
}

pub fn is_valid_square(file: char, rank: u32) -> bool {
    todo!("is there a square in file {file} and rank {rank}?")
}

pub fn grains_on_square(square: u32) -> u64 {
    todo!("return the number of grains on square {square}")
}

pub fn grains_on_light_squares(last_square: u32) -> u64 {
    todo!("return the number of grains on every second square, up to {last_square}")
}
