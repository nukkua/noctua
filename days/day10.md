# Day 10: Search mode

**Goal:** press `/`, type part of a song, artist or album, press Enter, and see only the matching tracks.
**Time:** about 2h.

## Read
1. `str::to_lowercase`, `str::contains`: https://doc.rust-lang.org/std/primitive.str.html#method.to_lowercase
2. Iterators: `filter`, `map`, `collect`: https://doc.rust-lang.org/book/ch13-02-iterators.html
3. Ratatui recipes (input, styling): https://ratatui.rs/recipes/
4. `String::push`, `String::pop`: https://doc.rust-lang.org/std/string/struct.String.html#method.push

## Tasks
- [ ] Write `library::search(tracks: &[Track], term: &str) -> Vec<usize>` (indexes of matching tracks). Match title, artist or album, ignoring case.
- [ ] Try it from a quick `main` call before touching the UI.
- [ ] Add `input: String` and `results: Vec<usize>` to `App`. With no search, results are the whole library.
- [ ] In `Mode::Normal`, `/` switches to `Mode::Search`. In search mode: printable chars append, `Backspace` removes, `Esc` cancels back to normal, `Enter` runs the search and goes back to normal.
- [ ] Draw the input at the bottom like vim: `/your query` with a cursor. Show result names in the main area (a plain list of lines is fine; Day 11 makes it a real list).
- [ ] An empty search (`/` then Enter) shows the whole library again.

## Guiding questions
1. Your `update` now behaves differently per mode. How did you structure it: one big match, or one function per mode? Why?
2. What should `j` do while in search mode? Make sure it types a `j`.
3. Why return indexes instead of `Vec<Track>` or `Vec<&Track>`? Try `Vec<&Track>` in `App` and read what the compiler says.
4. Does searching `beyonce` find `Beyoncé`? Is that worth fixing today? (Write down the answer; don't fix it yet.)
5. Should the list filter as you type, or only on Enter? What would each cost on a 10,000-track library?

## Self-check
- `/` → type → Enter shows only matching tracks. `Esc` leaves search mode with no side effects.
- Upper/lower case doesn't matter.

## Notes
