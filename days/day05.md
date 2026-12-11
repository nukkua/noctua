# Day 5: Making sound (first milestone)

**Goal:** play music from your terminal: `cargo run -- play 3` plays the third track of your library.
**Time:** about 2h.

## Read
1. The Rust Book, ch 10.1 "Generic Data Types": https://doc.rust-lang.org/book/ch10-01-syntax.html
2. The Rust Book, ch 12.1 "Accepting Command Line Arguments": https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html
3. rodio front page and its examples: https://docs.rs/rodio (check the docs match the version in your `Cargo.lock`; the stream-opening API changed in recent versions)
4. `rodio::Sink`: https://docs.rs/rodio/latest/rodio/struct.Sink.html
5. `rodio::Decoder` and `std::fs::File` + `BufReader`: https://docs.rs/rodio/latest/rodio/decoder/struct.Decoder.html

## Tasks
- [ ] Install the ALSA headers (see `AGENTS.md`), then `cargo add rodio`. Make sure `cargo build` works before writing any code.
- [ ] Read rodio's feature flags in its `Cargo.toml` / docs. Which of your formats are decoded by default? Note any that aren't.
- [ ] Get the smallest possible example from rodio's docs playing one file. Type it, don't paste it.
- [ ] Make `src/player.rs` with a `struct Player` that owns what rodio needs. Methods: `new()`, `play(&mut self, path: &Path)`, `toggle_pause`, `set_volume(v: f32)`.
- [ ] Read `std::env::args()` in `main`. Use `match` on the first argument: `list`, `play <n>`.
- [ ] Unknown command, missing number or a number past the end → print a short usage message, exit without panicking.
- [ ] Notice: the program exits and the music stops. Make `play` wait until the song ends (look at `Sink::sleep_until_end`).

## Guiding questions
1. `args()` gives you an iterator of `String`. Why is the first item not your command? How did you skip it?
2. How do you `match` on a `String`? (Hint: what type do string literals have?)
3. Why did the music stop when `main` returned? What does that tell you about who owns the audio stream, and why must `Player` keep it alive?
4. `Decoder::new` is generic over its reader. What's the type parameter, and why is `BufReader<File>` a good fit?
5. `"3".parse::<usize>()` can fail, and `3` can be past the end. Where does each error go in your code?

## Self-check
- `cargo run -- list` prints numbered tracks. `cargo run -- play 3` plays that song through to the end.
- 🎉 You built a real music player. Tell the agent what you'd improve.

## Notes
