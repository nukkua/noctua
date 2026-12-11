# Day 7: App state and architecture (+ week 1 review)

**Goal:** separate "what the app knows" from "how it looks" and "how it reacts to keys". This shape carries you through week 2.
**Time:** about 1h build, 1h review.

## Read
1. The Elm Architecture in ratatui: https://ratatui.rs/concepts/application-patterns/the-elm-architecture/
2. Component vs Elm patterns (skim, so you know the options): https://ratatui.rs/concepts/application-patterns/
3. `Layout`: https://ratatui.rs/concepts/layout/
4. The Rust Book, ch 5.3 "Method Syntax" (re-read `&self` vs `&mut self`): https://doc.rust-lang.org/book/ch05-03-method-syntax.html

## Tasks
- [ ] In `app.rs`, write `struct App` with at least `mode: Mode`, `library: Vec<Track>`, `now_playing` (you pick the type), `should_quit: bool`.
- [ ] Write `App::update(&mut self, key)`: today it only handles `q`.
- [ ] Write a render function that takes `&App` and a `Frame` and draws everything. It must not change the app.
- [ ] Split the screen with `Layout`: a main area on top, a one-line status bar at the bottom showing the mode (`NORMAL`) from your Day 2 function.
- [ ] `main.rs` should now be short: init, loop { render; read key; update }, restore.
- [ ] **Review:** read every file you wrote this week, top to bottom. Explain each one to the agent in your own words. List 3 things you'd do differently.

## Guiding questions
1. Why is `now_playing` an `Option`? Should it hold a `Track` (a copy) or an index into `library`? What does each choice cost? What should the screen show for `None`?
2. Why does `update` take `&mut self` and render take `&App`? What would go wrong if render could mutate?
3. Where should calls to the `Player` happen: in `update`, in render, or somewhere else? Where does the `Player` itself live: inside `App` or next to it? Why?
4. If you want to test "pressing `q` sets `should_quit`", which function do you test, and do you need a terminal for it?

## Self-check
- `main.rs` is under ~40 lines. The status bar shows `NORMAL`.
- You explained your week-1 code and the agent didn't need to correct a major misunderstanding.

## Notes
