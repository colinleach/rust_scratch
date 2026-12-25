# Introduction

Many programs spend most of their time waiting: for a file, for a web page, or for a user.
A thread that waits does nothing else, and thousands of threads need a lot of memory.

With *async* code, one thread can take care of many tasks.
While one of them waits, the thread works on another.

## `async` and `.await`

A function that may have to wait is marked with `async`, and `.await` marks the places where it waits:

```rust,ignore
async fn page_length(url: &str) -> usize {
    let page = download(url).await;
    page.len()
}
```

Calling an async function does not run it.
The call returns a *future*, a value that stands for work to be done.
Only `.await` starts it, and waits for its result:

```rust,ignore
let future = page_length("https://exercism.org");
let length = future.await;
```

`.await` is allowed only inside `async` code.

## A runtime

Something has to run the first future, and decide which task is next.
This is the job of a *runtime*, which is not part of the standard library.
The most common one is `tokio`.
It is a *crate*, a library that other people have published, and has to be listed in the file `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

It can then run your `main` function:

```rust,ignore
#[tokio::main]
async fn main() {
    let length = page_length("https://exercism.org").await;
    println!("{length}");
}
```

## Several things at once

Two `.await`s in a row wait for one thing after the other.
`join!` runs several futures at the same time, and waits for all of them:

```rust,ignore
let (first, second) = tokio::join!(page_length(url), page_length(other_url));
```

Async is for much waiting.
For much calculating, use threads.
