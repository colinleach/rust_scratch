# Instructions

A small museum has a visitors' book, which lies open in the entrance hall.
Everybody can write in it: the visitors, and all the guides, who share the one book.

So nobody has the book for themselves, and all the methods take `&self`.
The structs `VisitorsBook` and `Guide` are defined for you.
Leave the types and the signatures as they are.

## 1. Open the book, and sign it

Complete two functions:

- `open` takes the first entry, and returns a book with only this entry, which nobody has read yet;
- `sign` takes an entry, and adds it at the end of the book.

```rust
let book = VisitorsBook::open("Welcome!");
book.sign("Ada: what a lovely museum");
book.entries.borrow().len(); // => 2
```

## 2. Read the book

The director wants to know whether anybody reads the book.

Complete the method `read`.
It returns all the entries as one string, with a line break between them.
It also adds 1 to `times_read`.

```rust
let book = VisitorsBook::open("Welcome!");
book.sign("Ada: lovely");
book.read(); // => "Welcome!\nAda: lovely"
book.times_read.get(); // => 1
```

## 3. Agree with the last visitor

Many visitors have nothing new to say.

Complete the method `repeat_last`.
It adds a copy of the last entry to the end of the book.
If the book is empty, nothing happens.

```rust
let book = VisitorsBook::open("Welcome!");
book.repeat_last();
book.read(); // => "Welcome!\nWelcome!"
```

## 4. Sign only if the book is free

While somebody is reading the book, nobody else can write in it.

Complete the method `try_sign`.
It takes an entry, tries to add it to the book, and returns `true` if this worked.
If the entries are borrowed at the moment, it returns `false`.
It should never panic.

```rust
let book = VisitorsBook::open("Welcome!");
let page = book.entries.borrow();
book.try_sign("Ada: lovely"); // => false
drop(page);
book.try_sign("Ada: lovely"); // => true
```

## 5. Hire the guides

Complete two functions:

- `Guide::new` takes a name and the book, and returns a guide who shares this book;
- `show_around` takes the name of a visitor, and adds the entry `<VISITOR>, shown around by <GUIDE>` to the book.

```rust
use std::rc::Rc;

let book = Rc::new(VisitorsBook::open("Welcome!"));
let cyd = Guide::new("Cyd", &book);
cyd.show_around("Ada");
book.read(); // => "Welcome!\nAda, shown around by Cyd"
```
