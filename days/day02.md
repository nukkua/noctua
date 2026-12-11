# Day 2: Ownership, structs, enums

**Goal:** model the core ideas of noctua (a track on disk, an editor mode) as Rust types.
**Time:** about 2h. Ch 4 is the hardest chapter of the book: read it slowly.

## Read
1. The Rust Book, ch 4 "Understanding Ownership": https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
2. The Rust Book, ch 5 "Structs": https://doc.rust-lang.org/book/ch05-00-structs.html
3. The Rust Book, ch 6 "Enums and Pattern Matching": https://doc.rust-lang.org/book/ch06-00-enums.html
4. Rust by Example, custom types: https://doc.rust-lang.org/rust-by-example/custom_types.html
5. `Debug` derive: https://doc.rust-lang.org/std/fmt/trait.Debug.html

## Tasks
- [ ] In `main.rs`, define `struct Track` with fields `path`, `title`, `artist`, `album` and `duration_ms`. Choose the types yourself.
- [ ] Define `enum Mode` with variants `Normal`, `Search`, `Command`.
- [ ] Derive `Debug` on both. Build one `Track` by hand (use a song from your Day 1 `ffprobe` output) and print it with `{:?}` and `{:#?}`.
- [ ] Write a method on `Track` (inside `impl Track`) that returns the duration as `"m:ss"`, e.g. `3:07`.
- [ ] Write a function that takes a `Mode` and returns the text for the status line (`"NORMAL"`, `"SEARCH"`, `"COMMAND"`). Use `match`.
- [ ] Write a function that takes a `Track` and prints it. Call it twice with the same track. Read the compiler error. Fix it two different ways.
- [ ] Rustlings: `move_semantics`, `structs`, `enums`.

## Guiding questions
1. Why did you pick `String` (or `&str`) for `title`? What would break with the other one? And why might `path` want a different type than `String` (look at `std::path::PathBuf`)?
2. What type is right for `duration_ms`? Can a duration be negative?
3. Your "call it twice" error: what does "value moved" mean? What were your two fixes, and what does each one cost?
4. Why does `match` on `Mode` force you to handle every variant? Why is that good for a vim-like app?
5. For `"m:ss"`: how do you get minutes and seconds from milliseconds with `/` and `%`? How do you pad seconds to two digits? (Look at `format!` width options.)

## Self-check
- `cargo run` prints your track twice and the duration as `m:ss`.
- You can explain move vs borrow with your own code as the example.

## Notes
