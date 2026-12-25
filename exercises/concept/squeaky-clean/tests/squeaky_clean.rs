use squeaky_clean::*;

#[test]
fn task_1_a_space_is_unwanted() {
    assert!(is_unwanted(' '));
}

#[test]
#[ignore]
fn task_1_a_tab_is_unwanted() {
    assert!(is_unwanted('\t'));
}

#[test]
#[ignore]
fn task_1_a_digit_is_unwanted() {
    assert!(is_unwanted('7'));
}

#[test]
#[ignore]
fn task_1_other_characters_for_numbers_are_unwanted() {
    assert!(is_unwanted('½'));
}

#[test]
#[ignore]
fn task_1_a_letter_is_wanted() {
    assert!(!is_unwanted('é'));
}

#[test]
#[ignore]
fn task_1_a_hyphen_is_wanted() {
    assert!(!is_unwanted('-'));
}

#[test]
#[ignore]
fn task_2_hyphen() {
    assert_eq!(transform('-'), "_");
}

#[test]
#[ignore]
fn task_2_space() {
    assert_eq!(transform(' '), "");
}

#[test]
#[ignore]
fn task_2_digit() {
    assert_eq!(transform('4'), "");
}

#[test]
#[ignore]
fn task_2_upper_case_letter() {
    assert_eq!(transform('D'), "-d");
}

#[test]
#[ignore]
fn task_2_upper_case_letter_with_an_accent() {
    assert_eq!(transform('É'), "-é");
}

#[test]
#[ignore]
fn task_2_first_greek_letter() {
    assert_eq!(transform('α'), "?");
}

#[test]
#[ignore]
fn task_2_last_greek_letter() {
    assert_eq!(transform('ω'), "?");
}

#[test]
#[ignore]
fn task_2_upper_case_greek_letter() {
    assert_eq!(transform('Ω'), "-ω");
}

#[test]
#[ignore]
fn task_2_lower_case_letter() {
    assert_eq!(transform('b'), "b");
}

#[test]
#[ignore]
fn task_2_emoji() {
    assert_eq!(transform('😀'), "😀");
}

#[test]
#[ignore]
fn task_3_clean_an_empty_name() {
    assert_eq!(clean(""), "");
}

#[test]
#[ignore]
fn task_3_clean_a_clean_name() {
    assert_eq!(clean("àḃç"), "àḃç");
}

#[test]
#[ignore]
fn task_3_clean_camel_case() {
    assert_eq!(clean("numberOfCats"), "number-of-cats");
}

#[test]
#[ignore]
fn task_3_clean_a_mixture() {
    assert_eq!(clean("  a2b Cd-ω😀  "), "ab-cd_?😀");
}

#[test]
#[ignore]
fn task_3_clean_until_nothing_is_left() {
    assert_eq!(clean(" 12\n34 "), "");
}

#[test]
#[ignore]
fn task_4_name_that_is_short_enough() {
    assert!(fits("cat", 4));
}

#[test]
#[ignore]
fn task_4_name_at_the_limit() {
    assert!(fits("chat", 4));
}

#[test]
#[ignore]
fn task_4_name_that_is_too_long() {
    assert!(!fits("chats", 4));
}

#[test]
#[ignore]
fn task_4_name_at_the_limit_with_more_bytes() {
    assert!(fits("žába", 4));
}

#[test]
#[ignore]
fn task_5_checksum_of_an_empty_name() {
    assert_eq!(checksum(""), 0);
}

#[test]
#[ignore]
fn task_5_checksum_of_a_name() {
    assert_eq!(checksum("cat"), 312);
}

#[test]
#[ignore]
fn task_5_checksum_of_a_name_with_an_accent() {
    assert_eq!(checksum("é"), 233);
}
