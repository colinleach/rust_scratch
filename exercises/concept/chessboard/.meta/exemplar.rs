use std::ops::RangeInclusive;

pub fn rank_range() -> RangeInclusive<u32> {
    1..=8
}

pub fn file_range() -> RangeInclusive<char> {
    'A'..='H'
}

pub fn is_valid_square(file: char, rank: u32) -> bool {
    file_range().contains(&file) && rank_range().contains(&rank)
}

pub fn grains_on_square(square: u32) -> u64 {
    let mut grains = 1;
    for _ in 1..square {
        grains *= 2;
    }
    grains
}

pub fn grains_on_light_squares(last_square: u32) -> u64 {
    let mut total = 0;
    for square in (1..=last_square).step_by(2) {
        total += grains_on_square(square);
    }
    total
}
