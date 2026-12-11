# Day 1: Toolchain and first look

**Goal:** have Rust and rustlings working, and a music folder with real files whose tags you have looked at with your own eyes.
**Time:** about 2h (1h reading, 1h doing).

## Read (in this order)
1. The Rust Book, ch 1 "Getting Started": https://doc.rust-lang.org/book/ch01-00-getting-started.html
2. The Rust Book, ch 2 "Guessing Game": https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html (type it all, don't copy-paste)
3. The Rust Book, ch 3 "Common Programming Concepts": https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html
4. Rustlings setup: https://rustlings.rust-lang.org/
5. What audio tags are (ID3, Vorbis comments), skim: https://en.wikipedia.org/wiki/ID3

## Tasks
- [x] Check your toolchain: `rustc --version`, `cargo --version`. If missing, install with rustup: https://rustup.rs/
- [x] `cargo run` in this repo prints "Hello, world!".
- [x] Put 10–20 songs you own in a music folder (`~/Music` or any folder). Use subfolders like `Artist/Album/`. Mix formats if you can (mp3, flac, ogg). Free sources are in `AGENTS.md`.
- [x] Point noctua at it: `set -x NOCTUA_MUSIC_DIR ~/Music` (fish) and add it to your fish config so it survives restarts.
- [x] Look at one file's tags and duration: `ffprobe -hide_banner <file>` (part of ffmpeg). Try an mp3 and a flac.
- [x] Find (or make) the awkward cases and write their paths in `notes/library.md`: a file with missing tags, a non-audio file in the folder (e.g. `cover.jpg`), a name with spaces or accents. You will need them on Day 4.
- [x] Change `src/main.rs`: print your name, then use a `for` loop to print the numbers 1 to 5.
- [x] Rustlings: `variables`, `functions`, `if`.

## Guiding questions (answer them to the agent)
1. What is the difference between `cargo build`, `cargo run` and `cargo check`? When would you use `check`?
2. In the guessing game, why does `guess` need `.trim()` before `.parse()`?
3. What does `let mut` give you that `let` does not? What is shadowing, and how is it different?
4. Look at the `ffprobe` output. Which fields would a music player UI need? Are the tag names the same in mp3 and flac?
5. What should a player show for a file that has no title tag?

## Self-check: you're done when
- You can explain each line of your `main.rs` out loud.
- You have a music folder with real files and a list of the awkward ones.

## Notes
me sorprendio como rust tiene una gramatica estricta para decir las cosas
anotar el tipo
asignar el valor
shadowing crea una nueva variable usando el mismo binding
parse() devuelve un enum Result<T, E> y parse cambia el tipo de una variable a otro tipo, puede ser
en el type annotation o con turbofish
