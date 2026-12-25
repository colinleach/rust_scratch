use password_checker::*;

#[test]
fn task_1_good_password() {
    assert_eq!(
        check_password("Abcdefghij5#"),
        Ok("Abcdefghij5#".to_string())
    );
}

#[test]
#[ignore]
fn task_1_good_password_with_other_characters() {
    assert_eq!(
        check_password("été À la plage 2*"),
        Ok("été À la plage 2*".to_string())
    );
}

#[test]
#[ignore]
fn task_1_too_short() {
    assert_eq!(check_password("Abcdefghi5#"), Err(PasswordError::TooShort));
}

#[test]
#[ignore]
fn task_1_too_short_but_with_many_bytes() {
    assert_eq!(check_password("Éééééééé5#"), Err(PasswordError::TooShort));
}

#[test]
#[ignore]
fn task_1_no_uppercase_letter() {
    assert_eq!(
        check_password("abcdefghij5#"),
        Err(PasswordError::MissingUppercaseLetter)
    );
}

#[test]
#[ignore]
fn task_1_no_lowercase_letter() {
    assert_eq!(
        check_password("ABCDEFGHIJ5#"),
        Err(PasswordError::MissingLowercaseLetter)
    );
}

#[test]
#[ignore]
fn task_1_no_digit() {
    assert_eq!(
        check_password("Abcdefghijk#"),
        Err(PasswordError::MissingDigit)
    );
}

#[test]
#[ignore]
fn task_1_other_characters_for_numbers_are_not_digits() {
    assert_eq!(
        check_password("Abcdefghijk²#"),
        Err(PasswordError::MissingDigit)
    );
}

#[test]
#[ignore]
fn task_1_no_symbol() {
    assert_eq!(
        check_password("Abcdefghijk5"),
        Err(PasswordError::MissingSymbol)
    );
}

#[test]
#[ignore]
fn task_1_wrong_symbol() {
    assert_eq!(
        check_password("Abcdefghij5?"),
        Err(PasswordError::MissingSymbol)
    );
}

#[test]
#[ignore]
fn task_1_first_of_several_problems() {
    assert_eq!(check_password("abc"), Err(PasswordError::TooShort));
}

#[test]
#[ignore]
fn task_1_second_of_several_problems() {
    assert_eq!(
        check_password("            "),
        Err(PasswordError::MissingUppercaseLetter)
    );
}

#[test]
#[ignore]
fn task_2_message_ok() {
    assert_eq!(status_message(&Ok("Abcdefghij5#".to_string())), "OK");
}

#[test]
#[ignore]
fn task_2_message_too_short() {
    assert_eq!(
        status_message(&Err(PasswordError::TooShort)),
        "Error: has fewer than 12 characters"
    );
}

#[test]
#[ignore]
fn task_2_message_no_uppercase_letter() {
    assert_eq!(
        status_message(&Err(PasswordError::MissingUppercaseLetter)),
        "Error: has no upper-case letter"
    );
}

#[test]
#[ignore]
fn task_2_message_no_lowercase_letter() {
    assert_eq!(
        status_message(&Err(PasswordError::MissingLowercaseLetter)),
        "Error: has no lower-case letter"
    );
}

#[test]
#[ignore]
fn task_2_message_no_digit() {
    assert_eq!(
        status_message(&Err(PasswordError::MissingDigit)),
        "Error: has no digit"
    );
}

#[test]
#[ignore]
fn task_2_message_no_symbol() {
    assert_eq!(
        status_message(&Err(PasswordError::MissingSymbol)),
        "Error: has no symbol"
    );
}

#[test]
#[ignore]
fn task_3_expiry() {
    assert_eq!(parse_expiry("30"), Ok(30));
}

#[test]
#[ignore]
fn task_3_shortest_expiry() {
    assert_eq!(parse_expiry("1"), Ok(1));
}

#[test]
#[ignore]
fn task_3_longest_expiry() {
    assert_eq!(parse_expiry("365"), Ok(365));
}

#[test]
#[ignore]
fn task_3_expiry_too_short() {
    assert_eq!(parse_expiry("0"), Err(ExpiryError::OutOfRange));
}

#[test]
#[ignore]
fn task_3_expiry_too_long() {
    assert_eq!(parse_expiry("366"), Err(ExpiryError::OutOfRange));
}

#[test]
#[ignore]
fn task_3_expiry_in_words() {
    assert_eq!(parse_expiry("a month"), Err(ExpiryError::NotANumber));
}

#[test]
#[ignore]
fn task_3_empty_expiry() {
    assert_eq!(parse_expiry(""), Err(ExpiryError::NotANumber));
}

#[test]
#[ignore]
fn task_4_expiry_that_is_valid() {
    assert_eq!(expiry_or_default("30"), 30);
}

#[test]
#[ignore]
fn task_4_expiry_that_is_not_a_number() {
    assert_eq!(expiry_or_default("never"), 90);
}

#[test]
#[ignore]
fn task_4_expiry_that_is_out_of_range() {
    assert_eq!(expiry_or_default("1000"), 90);
}
