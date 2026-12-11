# Day 13: Command mode and your first tests

**Goal:** `:` opens a command line (`:q`, `:vol 50`, `:shuffle`, `:repeat`), parsed into an enum, with unit tests.
**Time:** about 2h.

## Read
1. The Rust Book, ch 11 "Writing Automated Tests": https://doc.rust-lang.org/book/ch11-00-testing.html
2. `str::split_whitespace`: https://doc.rust-lang.org/std/primitive.str.html#method.split_whitespace
3. `str::parse`: https://doc.rust-lang.org/std/primitive.str.html#method.parse
4. `FromStr` trait (optional, nicer API): https://doc.rust-lang.org/std/str/trait.FromStr.html
5. Slice patterns in `match` (`[a, b]`): https://doc.rust-lang.org/reference/patterns.html#slice-patterns
6. Shuffling: the `rand` crate's `SliceRandom::shuffle`: https://docs.rs/rand/latest/rand/seq/trait.SliceRandom.html

## Tasks
- [ ] Define `enum Command { Quit, Volume(u8), Shuffle, Repeat }` in a new `src/command.rs`.
- [ ] Write `parse(input: &str) -> Result<Command, String>` (or `anyhow::Result`). Unknown commands and bad numbers return an error with a useful message.
- [ ] Write tests **before** wiring it into the UI: `q`, `quit`, `vol 50`, `vol` (missing number), `vol 500`, `vol abc`, `  shuffle  `, `nope`.
- [ ] `cargo test` until green.
- [ ] Wire it: `:` in normal mode → `Mode::Command`, reuse your Day 10 input handling, Enter → parse → run, errors go to the status bar.
- [ ] `:shuffle` shuffles your queue (`cargo add rand`). `:repeat` cycles a repeat mode (off → all → one) that your "next track" logic respects. Show the repeat mode in the status bar.

## Guiding questions
1. Why is the parser easy to test but `update` harder? What makes a function testable?
2. `vol 500`: is that a parse error or a valid command that the player clamps? Where should the check live?
3. Your `:vol 50` is 0–100 but `Sink::set_volume` takes an `f32` where 1.0 is normal. Where do you convert?
4. Could you reuse the same text-input code for `/` and `:`? What's different between them?
5. What does `#[cfg(test)]` do, and why does `mod tests` usually sit at the bottom of the file?

## Self-check
- `cargo test` passes with at least 8 test cases.
- `:vol 30`, `:shuffle`, `:repeat`, `:q` work in the app; `:nope` shows an error in the status bar.

## Notes
