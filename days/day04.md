# Day 4: Files and tags

**Goal:** replace the fake `library::scan` with a real walk over your music folder. Your first Rust program that reads the outside world.
**Time:** about 2h.

## Read
1. `std::path` (`Path` vs `PathBuf`, `extension`, `file_stem`): https://doc.rust-lang.org/std/path/
2. `std::env::var`: https://doc.rust-lang.org/std/env/fn.var.html
3. walkdir (front page + `WalkDir::new`): https://docs.rs/walkdir
4. lofty (front page, then `read_from_path`, the `TaggedFileExt`, `Accessor` and `AudioFile` traits): https://docs.rs/lofty
5. `Option` combinators (`map`, `unwrap_or`, `unwrap_or_else`): https://doc.rust-lang.org/std/option/enum.Option.html
6. Sorting: `slice::sort_by` and `str::cmp`: https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by

## Tasks
- [ ] Add dependencies: `cargo add walkdir lofty`.
- [ ] In `main`, read the folder from `NOCTUA_MUSIC_DIR`. If it isn't set, fall back to `$HOME/Music`.
- [ ] First, make `scan` only walk the folder and print every path it finds. No tags yet.
- [ ] Keep only audio files. Decide how: by extension? By asking lofty? Write down why.
- [ ] For each audio file, read title, artist, album and duration with lofty and build a `Track`. A missing title falls back to the file name; missing artist/album fall back to something like `Unknown`.
- [ ] One broken file must not stop the whole scan. Decide: skip it silently, or skip it and count it?
- [ ] Sort by artist, then album, then title. Print the library from `main`.
- [ ] Run it against your Day 1 awkward files. Then point it at a folder that doesn't exist. What happens?

## Guiding questions
1. Why walk and print paths first, before reading any tags?
2. `extension()` returns `Option<&OsStr>`, not `&str`. Why? What's an `OsStr` for?
3. lofty gives you `Option<Cow<str>>` for the title. What do `Option` and `Cow` each tell you? How did you turn it into a `String`?
4. A whole-scan error (`?`) vs a per-file error (skip): which errors in your code are which, and why?
5. Sorting by three keys: how did you chain them? (Look at `Ordering::then_with`.)
6. Lofty's duration is a `Duration`. How did you get it into `duration_ms`? Is `u128` → your type a lossless conversion?

## Self-check
- `cargo run` prints your whole library, sorted, with durations as `m:ss`.
- The `cover.jpg` is not in the list, the untagged file shows its file name, and a missing folder gives a readable error, not a panic.

## Notes
