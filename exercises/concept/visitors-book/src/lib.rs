use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug)]
pub struct VisitorsBook {
    pub entries: RefCell<Vec<String>>,
    pub times_read: Cell<u32>,
}

#[derive(Debug)]
pub struct Guide {
    pub name: String,
    pub book: Rc<VisitorsBook>,
}

impl VisitorsBook {
    pub fn open(first_entry: &str) -> Self {
        todo!("open a book with the entry {first_entry:?}")
    }

    pub fn sign(&self, entry: &str) {
        todo!("add {entry:?} to {self:?}")
    }

    pub fn read(&self) -> String {
        todo!("return the entries of {self:?}")
    }

    pub fn repeat_last(&self) {
        todo!("repeat the last entry of {self:?}")
    }

    pub fn try_sign(&self, entry: &str) -> bool {
        todo!("try to add {entry:?} to {self:?}")
    }
}

impl Guide {
    pub fn new(name: &str, book: &Rc<VisitorsBook>) -> Self {
        todo!("give {book:?} to {name}")
    }

    pub fn show_around(&self, visitor: &str) {
        todo!("let {self:?} show {visitor} around")
    }
}
