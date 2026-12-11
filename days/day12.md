# Day 12: Queue view and tabs

**Goal:** two views, Library and Queue, switched with `1`/`2`, and your own play queue that `a`/`A` add to.
**Time:** about 2h.

## Read
1. `Tabs` widget: https://docs.rs/ratatui/latest/ratatui/widgets/struct.Tabs.html
2. Layout, constraints: https://ratatui.rs/concepts/layout/
3. `VecDeque`: https://doc.rust-lang.org/std/collections/struct.VecDeque.html (`push_front`, `push_back`, `pop_front`)
4. The Rust Book, ch 10.3 lifetimes (only if the compiler complains about borrowing two fields of `App`): https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html

## Tasks
- [ ] Add a queue to `App`. Decide what it holds (indexes? tracks?) and which collection fits "add to front" and "add to back".
- [ ] Add an `enum View { Library, Queue }` to `App`. `1`/`2` switch views; draw `Tabs` at the top showing which one is active.
- [ ] The Queue view shows the queue as a list with its own selection.
- [ ] In the Library view, `a` → play next (front of the queue), `A` → play later (back). Show a short confirmation in the status bar.
- [ ] `]` and the end-of-song check from Day 9 now take the next track from the queue first, then fall back to the library order. Decide what `[` does now.
- [ ] Make `j`/`k`/`gg`/`G` work in both views without copy-pasting the movement code.

## Guiding questions
1. Do you need two `ListState`s or one? What happens to your Library selection when you visit Queue and come back?
2. How did you avoid duplicating the `j`/`k` logic? A function taking what parameters?
3. Your queue stores indexes into `library`. What happens to them if the library is re-sorted or re-scanned? Is that a problem today?
4. You might hit "cannot borrow `app` as mutable because it is also borrowed as immutable". Which two borrows clashed, and how did you split them?

## Self-check
- `1`/`2` switch views and the tab bar shows which is active.
- `a` on a track makes it play right after the current one, and it appears in your Queue view until it plays.

## Notes
