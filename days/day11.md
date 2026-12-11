# Day 11: Lists and selection

**Goal:** move through results with `j`/`k`/`gg`/`G` and play the selected song with Enter.
**Time:** about 2h.

## Read
1. `List` widget: https://docs.rs/ratatui/latest/ratatui/widgets/struct.List.html
2. `ListState`: https://docs.rs/ratatui/latest/ratatui/widgets/struct.ListState.html
3. Stateful widgets, `render_stateful_widget`: https://docs.rs/ratatui/latest/ratatui/struct.Frame.html#method.render_stateful_widget
4. `Option` combinators (`map`, `unwrap_or`): https://doc.rust-lang.org/std/option/enum.Option.html

## Tasks
- [ ] Render `results` (indexes into the library) as a `List` with a highlight style and a `> ` highlight symbol.
- [ ] Keep a `ListState` in `App`. Select the first item when new results arrive (or nothing if empty).
- [ ] `j`/`k` move down/up. Decide: stop at the ends, or wrap around?
- [ ] Hook your Day 8 `gg` to "select first", and `G` to "select last".
- [ ] `Enter` in normal mode plays the selected track. Make `]`/`[` continue from there.
- [ ] Show each row as `title — artist  (m:ss)` using your Day 2 duration method.

## Guiding questions
1. `ListState::selected()` returns `Option<usize>`. What should `j` do when it's `None`? When results are empty?
2. Why does `render_stateful_widget` need `&mut ListState` even though render shouldn't change app state? How does that fit your Day 7 rule?
3. Selecting index `len - 1` when `len == 0`: what happens with `usize`? How do you avoid it?
4. The list scrolls by itself when you move past the bottom. Which part of ratatui does that?

## Self-check
- Search, move with `j`/`k`/`gg`/`G`, Enter plays the song.
- No panic on empty results or on `G` with zero items.

## Notes
