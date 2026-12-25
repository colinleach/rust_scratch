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
    todo!("check the password {password}")
}

pub fn status_message(result: &Result<String, PasswordError>) -> &'static str {
    todo!("return a message about {result:?}")
}

pub fn parse_expiry(text: &str) -> Result<u32, ExpiryError> {
    todo!("return the number of days in {text:?}")
}

pub fn expiry_or_default(text: &str) -> u32 {
    todo!("return the number of days in {text:?}, or 90")
}
