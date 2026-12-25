pub fn log_level(line: &str) -> &str {
    if line.starts_with("[INFO]") {
        "INFO"
    } else if line.starts_with("[WARNING]") {
        "WARNING"
    } else {
        "ERROR"
    }
}

pub fn message(line: &str) -> &str {
    let start = log_level(line).len() + 3;
    line[start..].trim()
}

pub fn reformat(line: &str) -> String {
    let level = log_level(line).to_lowercase();
    message(line).to_string() + " (" + &level + ")"
}

pub fn short_format(line: &str) -> String {
    let level = log_level(line);
    let number = if level == "INFO" {
        "1:"
    } else if level == "WARNING" {
        "2:"
    } else {
        "3:"
    };
    number.to_string() + message(line)
}
