#[derive(Debug, Clone, PartialEq)]
pub enum PasswordError {
    TooShort,
    MissingUppercaseLetter,
    MissingLowercaseLetter,
    MissingDigit,
    MissingSymbol,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExpiryError {
    NotANumber,
    OutOfRange,
}

pub fn check_password(password: &str) -> Result<String, PasswordError> {
    let mut has_uppercase = false;
    let mut has_lowercase = false;
    let mut has_digit = false;
    let mut has_symbol = false;
    for c in password.chars() {
        match c {
            '!' | '@' | '#' | '$' | '%' | '^' | '&' | '*' => has_symbol = true,
            '0'..='9' => has_digit = true,
            c if c.is_uppercase() => has_uppercase = true,
            c if c.is_lowercase() => has_lowercase = true,
            _ => {}
        }
    }
    if password.chars().count() < 12 {
        Err(PasswordError::TooShort)
    } else if !has_uppercase {
        Err(PasswordError::MissingUppercaseLetter)
    } else if !has_lowercase {
        Err(PasswordError::MissingLowercaseLetter)
    } else if !has_digit {
        Err(PasswordError::MissingDigit)
    } else if !has_symbol {
        Err(PasswordError::MissingSymbol)
    } else {
        Ok(password.to_string())
    }
}

pub fn status_message(result: &Result<String, PasswordError>) -> &'static str {
    match result {
        Ok(_) => "OK",
        Err(PasswordError::TooShort) => "Error: has fewer than 12 characters",
        Err(PasswordError::MissingUppercaseLetter) => "Error: has no upper-case letter",
        Err(PasswordError::MissingLowercaseLetter) => "Error: has no lower-case letter",
        Err(PasswordError::MissingDigit) => "Error: has no digit",
        Err(PasswordError::MissingSymbol) => "Error: has no symbol",
    }
}

pub fn parse_expiry(text: &str) -> Result<u32, ExpiryError> {
    match text.parse::<u32>() {
        Ok(days) if (1..=365).contains(&days) => Ok(days),
        Ok(_) => Err(ExpiryError::OutOfRange),
        Err(_) => Err(ExpiryError::NotANumber),
    }
}

pub fn expiry_or_default(text: &str) -> u32 {
    parse_expiry(text).unwrap_or(90)
}
