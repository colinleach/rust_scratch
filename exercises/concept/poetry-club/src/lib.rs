pub fn first_line(poem: &str) -> &str {
    todo!("return the first line of {poem:?}")
}

pub fn longer_line<'a>(first: &'a str, second: &'a str) -> &'a str {
    todo!("return the longer one of {first:?} and {second:?}")
}

pub fn find_line<'a>(poem: &'a str, word: &str) -> Option<&'a str> {
    todo!("find {word:?} in {poem:?}")
}

#[derive(Debug, PartialEq)]
pub struct Couplet<'a> {
    pub first: &'a str,
    pub second: &'a str,
}

impl<'a> Couplet<'a> {
    pub fn from_poem(poem: &'a str) -> Option<Self> {
        todo!("return the first two lines of {poem:?}")
    }

    pub fn last_word(&self) -> &'a str {
        todo!("return the last word of {self:?}")
    }
}

pub fn back_door_words(poem: &str) -> Vec<&str> {
    todo!("return the last word of each line of {poem:?}")
}
