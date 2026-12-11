# Day 8: Normal-mode keys

**Goal:** the app reacts like vim in normal mode: `space`, `]`, `[`, `+`, `-` control the player, and two-key sequences like `gg` work.
**Time:** about 2h.

## Read
1. The Rust Book, ch 6.2 "match": https://doc.rust-lang.org/book/ch06-02-match.html
2. The Rust Book, ch 19 "Patterns and Matching" (match guards, `|` patterns): https://doc.rust-lang.org/book/ch19-00-patterns.html
3. crossterm `KeyEvent`, `KeyCode`, `KeyModifiers`, `KeyEventKind`: https://docs.rs/crossterm/latest/crossterm/event/struct.KeyEvent.html
4. Vim's own idea of operators and pending keys: in vim, `:help motion.txt` and `:help showcmd`

## Tasks
- [ ] In `update`, match on `KeyCode`: `Char(' ')` → play/pause, `]` → next track in the library, `[` → previous, `+`/`-` → volume up/down.
- [ ] Volume up/down needs the current volume. Read it from the `Sink`, change it by a step, clamp it, set it.
- [ ] Ignore key *release* events (check `KeyEventKind`). Did you see double actions before?
- [ ] Add a "pending key" to `App` so `g` then `g` triggers "go to top". For now, show a message like `top` in the status bar. A different key after `g` should cancel it.
- [ ] Show the pending key in the bottom-right corner, like vim's `showcmd`.
- [ ] When playing a file fails (move one away while noctua runs), store the error message in `App` and show it in the status bar instead of crashing.

## Guiding questions
1. What state do you need to remember between two key presses to recognise `gg`? What type fits it?
2. What should happen on `g` then `j`? On `g` then `Esc`?
3. `]` on the last track: stop, or wrap to the first? `[` three seconds into a song: previous track, or restart this one like most players?
4. `+` on many keyboards needs Shift. Does crossterm give you `Char('+')` or `Char('=')` with a modifier? Test it.
5. Clamping volume: which std method on `f32` does it in one call?

## Self-check
- All five keys work while music plays. `gg` is recognised; `g` + anything else is cancelled.
- A missing file shows an error in the status bar; the app keeps running.

## Notes
