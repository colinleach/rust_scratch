use secrets::*;

#[test]
fn task_1_shift_back_by_two() {
    assert_eq!(shift_back(0b1001_0110, 2), 0b0010_0101);
}

#[test]
#[ignore]
fn task_1_shift_back_by_nothing() {
    assert_eq!(shift_back(0b1001_0110, 0), 0b1001_0110);
}

#[test]
#[ignore]
fn task_1_shift_back_until_nothing_is_left() {
    assert_eq!(shift_back(0b0110_0110, 7), 0);
}

#[test]
#[ignore]
fn task_2_set_bits_that_are_clear() {
    assert_eq!(set_bits(0b0000_0110, 0b0000_0101), 0b0000_0111);
}

#[test]
#[ignore]
fn task_2_set_bits_that_are_set_already() {
    assert_eq!(set_bits(0b1111_0000, 0b0011_0000), 0b1111_0000);
}

#[test]
#[ignore]
fn task_2_set_no_bits() {
    assert_eq!(set_bits(0b0101_1010, 0), 0b0101_1010);
}

#[test]
#[ignore]
fn task_3_flip_some_bits() {
    assert_eq!(flip_bits(0b0000_1100, 0b0000_0101), 0b0000_1001);
}

#[test]
#[ignore]
fn task_3_flip_all_bits() {
    assert_eq!(flip_bits(0b1010_0101, 0b1111_1111), 0b0101_1010);
}

#[test]
#[ignore]
fn task_3_flip_no_bits() {
    assert_eq!(flip_bits(0b1010_0101, 0), 0b1010_0101);
}

#[test]
#[ignore]
fn task_4_clear_some_bits() {
    assert_eq!(clear_bits(0b0000_0110, 0b0000_0101), 0b0000_0010);
}

#[test]
#[ignore]
fn task_4_clear_bits_that_are_clear_already() {
    assert_eq!(clear_bits(0b0000_1111, 0b1111_0000), 0b0000_1111);
}

#[test]
#[ignore]
fn task_4_clear_all_bits() {
    assert_eq!(clear_bits(0b1011_0110, 0b1111_1111), 0);
}

#[test]
#[ignore]
fn task_5_a_bit_that_is_set() {
    assert!(is_bit_set(0b0000_0101, 2));
}

#[test]
#[ignore]
fn task_5_a_bit_that_is_clear() {
    assert!(!is_bit_set(0b0000_0101, 1));
}

#[test]
#[ignore]
fn task_5_the_rightmost_bit() {
    assert!(is_bit_set(0b0000_0001, 0));
}

#[test]
#[ignore]
fn task_5_the_leftmost_bit() {
    assert!(is_bit_set(0b1000_0000, 7));
}

#[test]
#[ignore]
fn task_6_decrypt_a_number() {
    assert_eq!(decrypt(0b1101_0011), 0b0000_1011);
}

#[test]
#[ignore]
fn task_6_decrypt_ignores_the_two_leftmost_bits() {
    assert_eq!(decrypt(0b0001_0011), 0b0000_1011);
}

#[test]
#[ignore]
fn task_6_decrypt_zero() {
    assert_eq!(decrypt(0), 0b0000_1111);
}
