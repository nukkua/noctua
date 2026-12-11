# Day 3: Modules, collections, errors

**Goal:** give noctua its real file layout and learn how Rust handles errors, before real files can fail.
**Time:** about 2h.

## Read
1. The Rust Book, ch 7 "Packages, Crates, and Modules": https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
2. The Rust Book, ch 8 "Common Collections" (focus on `Vec` and `String`): https://doc.rust-lang.org/book/ch08-00-common-collections.html
3. The Rust Book, ch 9 "Error Handling": https://doc.rust-lang.org/book/ch09-00-error-handling.html
4. `anyhow` docs (read the front page only): https://docs.rs/anyhow
5. `cargo add`: https://doc.rust-lang.org/cargo/commands/cargo-add.html

## Tasks
- [ ] Split the code into three files: `src/main.rs`, `src/library.rs` (finding and reading music files), `src/app.rs` (app state: `Mode`, later `App`). Decide where `Track` lives and say why.
- [ ] Add anyhow: `cargo add anyhow`. Look at what changed in `Cargo.toml`.
- [ ] In `library.rs`, write `scan(dir: &Path) -> anyhow::Result<Vec<Track>>` that ignores `dir` and returns 3 fake tracks for now.
- [ ] Make `main` return `anyhow::Result<()>` and call `scan(...)?`.
- [ ] Make the fake function fail (use `anyhow::bail!`). Run it. What does the output look like?
- [ ] Add `.context("...")` to the call and run it again. Compare the two outputs.
- [ ] Loop over the result and print each track with its position number (look up `.iter().enumerate()`).
- [ ] Rustlings: `modules`, `vecs`, `strings`, `error_handling`.

## Guiding questions
1. What does `mod library;` in `main.rs` actually do? What does `pub` change?
2. Why do you need `crate::` or `super::` sometimes? Which one did you use, and why?
3. `unwrap()` vs `?` vs `expect()`: when is each one OK in this project?
4. What does `?` do to a `Result` in one sentence? Why can't you use `?` in a `main` that returns `()`?
5. `for t in tracks` vs `for t in &tracks`: what happens to `tracks` after each?

## Self-check
- `cargo run` works with three files.
- You can show the agent an error message with your context string in it.

## Notes
