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
        Self {
            entries: RefCell::new(vec![first_entry.to_string()]),
            times_read: Cell::new(0),
        }
    }

    pub fn sign(&self, entry: &str) {
        self.entries.borrow_mut().push(entry.to_string());
    }

    pub fn read(&self) -> String {
        self.times_read.set(self.times_read.get() + 1);
        self.entries.borrow().join("\n")
    }

    pub fn repeat_last(&self) {
        let last = self.entries.borrow().last().cloned();
        if let Some(entry) = last {
            self.sign(&entry);
        }
    }

    pub fn try_sign(&self, entry: &str) -> bool {
        match self.entries.try_borrow_mut() {
            Ok(mut entries) => {
                entries.push(entry.to_string());
                true
            }
            Err(_) => false,
        }
    }
}

impl Guide {
    pub fn new(name: &str, book: &Rc<VisitorsBook>) -> Self {
        Self {
            name: name.to_string(),
            book: Rc::clone(book),
        }
    }

    pub fn show_around(&self, visitor: &str) {
        self.book
            .sign(&format!("{visitor}, shown around by {}", self.name));
    }
}
