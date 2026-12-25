pub fn is_unwanted(c: char) -> bool {
    c.is_whitespace() || c.is_numeric()
}

pub fn transform(c: char) -> String {
    match c {
        '-' => "_".to_string(),
        'α'..='ω' => "?".to_string(),
        c if is_unwanted(c) => String::new(),
        c if c.is_uppercase() => format!("-{}", c.to_lowercase()),
        c => c.to_string(),
    }
}

pub fn clean(name: &str) -> String {
    let mut cleaned = String::new();
    for c in name.chars() {
        cleaned.push_str(&transform(c));
    }
    cleaned
}

pub fn fits(name: &str, limit: usize) -> bool {
    name.chars().count() <= limit
}

pub fn checksum(name: &str) -> u32 {
    let mut sum = 0;
    for c in name.chars() {
        sum += c as u32;
    }
    sum
}
