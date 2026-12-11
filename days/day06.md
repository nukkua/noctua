# Day 6: First TUI

**Goal:** a full-screen terminal app that draws a box titled "noctua" and quits with `q`, leaving your terminal clean.
**Time:** about 2h.

## Read
1. Ratatui "Hello Ratatui" tutorial: https://ratatui.rs/tutorials/hello-ratatui/
2. Ratatui concepts, rendering: https://ratatui.rs/concepts/rendering/
3. `Block` widget: https://docs.rs/ratatui/latest/ratatui/widgets/struct.Block.html
4. crossterm events: https://docs.rs/crossterm/latest/crossterm/event/
5. Raw mode, what it is: https://docs.rs/crossterm/latest/crossterm/terminal/index.html#raw-mode
6. Check the ratatui version you install: `ratatui::init()` / `ratatui::restore()` exist in recent versions. Read https://docs.rs/ratatui/latest/ratatui/fn.init.html

## Tasks
- [ ] `cargo add ratatui crossterm`. Keep your Day 5 CLI working (put the TUI behind a `tui` argument, or no argument).
- [ ] Start the terminal, loop: draw a frame, wait for a key, quit on `q`.
- [ ] Draw a `Block` with borders and the title "noctua" filling the whole screen.
- [ ] Inside it, show a `Paragraph` with how many tracks `library::scan` found and the first one (scanned once at startup is fine today).
- [ ] Make sure the terminal is restored when: you press `q`; your code returns an `Err`; your code panics (add a temporary `panic!` to test).

## Guiding questions
1. What is raw mode, and why does a TUI need it? What breaks in your shell if you forget to turn it off?
2. What is the "alternate screen"? What did your terminal look like after quitting, with and without it?
3. Ratatui redraws the whole frame every time. Why is that cheap? (Hint: read about the buffer diff in the rendering page.)
4. Why does `event::read()` block? Is that a problem yet? (It will be on Day 9.)
5. How does `ratatui::init()` handle the panic case for you? What would you need to do without it?

## Self-check
- `cargo run` opens a bordered "noctua" screen showing your library count; `q` quits; your shell prompt is normal afterwards, even after a panic.

## Notes
