pub fn first_line(poem: &str) -> &str {
    poem.lines().next().unwrap_or("")
}

pub fn longer_line<'a>(first: &'a str, second: &'a str) -> &'a str {
    if second.len() > first.len() {
        second
    } else {
        first
    }
}

pub fn find_line<'a>(poem: &'a str, word: &str) -> Option<&'a str> {
    poem.lines().find(|line| line.contains(word))
}

#[derive(Debug, PartialEq)]
pub struct Couplet<'a> {
    pub first: &'a str,
    pub second: &'a str,
}

impl<'a> Couplet<'a> {
    pub fn from_poem(poem: &'a str) -> Option<Self> {
        let mut lines = poem.lines();
        match (lines.next(), lines.next()) {
            (Some(first), Some(second)) => Some(Self { first, second }),
            _ => None,
        }
    }

    pub fn last_word(&self) -> &'a str {
        self.second.split_whitespace().last().unwrap_or("")
    }
}

pub fn back_door_words(poem: &str) -> Vec<&str> {
    let mut words = Vec::new();
    for line in poem.lines() {
        if let Some(word) = line.split_whitespace().last() {
            words.push(word);
        }
    }
    words
}
