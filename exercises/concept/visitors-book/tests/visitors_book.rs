use std::cell::{Cell, RefCell};
use std::rc::Rc;
use visitors_book::*;

#[test]
fn task_1_open_a_book() {
    assert_eq!(
        VisitorsBook::open("Welcome!").entries.borrow().as_slice(),
        ["Welcome!"]
    );
}

#[test]
#[ignore]
fn task_1_sign_the_book() {
    let book = VisitorsBook::open("Welcome!");
    book.sign("Ada: what a lovely museum");
    book.sign("Bob: the coffee was cold");
    assert_eq!(
        *book.entries.borrow(),
        [
            "Welcome!",
            "Ada: what a lovely museum",
            "Bob: the coffee was cold"
        ]
    );
}

#[test]
#[ignore]
fn task_2_read_the_book() {
    let book = VisitorsBook::open("Welcome!");
    assert_eq!(book.read(), "Welcome!");
    book.entries.borrow_mut().push("Ada: lovely".to_string());
    assert_eq!(book.read(), "Welcome!\nAda: lovely");
}

#[test]
#[ignore]
fn task_2_count_the_readers() {
    let book = VisitorsBook::open("Welcome!");
    assert_eq!(book.times_read.get(), 0);
    book.read();
    book.read();
    book.read();
    assert_eq!(book.times_read.get(), 3);
}

#[test]
#[ignore]
fn task_3_repeat_the_last_entry() {
    let book = VisitorsBook::open("Welcome!");
    book.entries.borrow_mut().push("Ada: lovely".to_string());
    book.repeat_last();
    assert_eq!(
        *book.entries.borrow(),
        ["Welcome!", "Ada: lovely", "Ada: lovely"]
    );
}

#[test]
#[ignore]
fn task_3_repeat_in_an_empty_book() {
    let book = VisitorsBook {
        entries: RefCell::new(Vec::new()),
        times_read: Cell::new(0),
    };
    book.repeat_last();
    assert_eq!(book.entries.borrow().len(), 0);
}

#[test]
#[ignore]
fn task_4_try_to_sign_a_free_book() {
    let book = VisitorsBook::open("Welcome!");
    assert!(book.try_sign("Ada: lovely"));
    assert_eq!(*book.entries.borrow(), ["Welcome!", "Ada: lovely"]);
}

#[test]
#[ignore]
fn task_4_try_to_sign_while_somebody_reads() {
    let book = VisitorsBook::open("Welcome!");
    let page = book.entries.borrow();
    assert!(!book.try_sign("Ada: lovely"));
    assert_eq!(*page, ["Welcome!"]);
}

#[test]
#[ignore]
fn task_4_try_to_sign_while_somebody_writes() {
    let book = VisitorsBook::open("Welcome!");
    let page = book.entries.borrow_mut();
    assert!(!book.try_sign("Ada: lovely"));
    assert_eq!(*page, ["Welcome!"]);
}

#[test]
#[ignore]
fn task_5_guides_share_a_book() {
    let book = Rc::new(VisitorsBook::open("Welcome!"));
    let cyd = Guide::new("Cyd", &book);
    let dan = Guide::new("Dan", &book);
    assert_eq!(cyd.name, "Cyd");
    assert!(Rc::ptr_eq(&cyd.book, &book));
    assert!(Rc::ptr_eq(&dan.book, &book));
}

#[test]
#[ignore]
fn task_5_guides_write_in_the_same_book() {
    let book = Rc::new(VisitorsBook::open("Welcome!"));
    let cyd = Guide::new("Cyd", &book);
    let dan = Guide::new("Dan", &book);
    cyd.show_around("Ada");
    dan.show_around("Bob");
    assert_eq!(
        *book.entries.borrow(),
        [
            "Welcome!",
            "Ada, shown around by Cyd",
            "Bob, shown around by Dan"
        ]
    );
}
