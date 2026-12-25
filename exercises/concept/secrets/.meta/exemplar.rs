pub fn shift_back(value: u8, places: u32) -> u8 {
    value >> places
}

pub fn set_bits(value: u8, mask: u8) -> u8 {
    value | mask
}

pub fn flip_bits(value: u8, mask: u8) -> u8 {
    value ^ mask
}

pub fn clear_bits(value: u8, mask: u8) -> u8 {
    value & !mask
}

pub fn is_bit_set(value: u8, position: u32) -> bool {
    (value & (1 << position)) != 0
}

pub fn decrypt(value: u8) -> u8 {
    shift_back(flip_bits(clear_bits(value, 0b1100_0000), 0b0011_1100), 2)
}
