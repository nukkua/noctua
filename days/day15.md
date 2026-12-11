# Day 15: Polish and ship

**Goal:** a help popup, clean `cargo clippy`, passing tests, a real `README.md`, and a retro.
**Time:** about 2h.

## Read
1. Clippy: https://doc.rust-lang.org/clippy/
2. Center a widget / popups: https://ratatui.rs/recipes/layout/center-a-widget/
3. `Clear` widget: https://docs.rs/ratatui/latest/ratatui/widgets/struct.Clear.html
4. `Table` widget (nice for a keymap): https://docs.rs/ratatui/latest/ratatui/widgets/struct.Table.html
5. Make a README: https://www.makeareadme.com/

## Tasks
- [ ] `?` toggles a centered help popup listing the keymap (from `AGENTS.md`). `?` or `Esc` closes it. Draw `Clear` under it.
- [ ] `cargo clippy` and fix every warning. For each fix, be able to say why clippy was right (or why you allowed it).
- [ ] `cargo fmt`.
- [ ] `cargo test` passes.
- [ ] Write `README.md` in the repo root: what noctua is, a screenshot or asciinema, requirements (ALSA headers, a music folder, `NOCTUA_MUSIC_DIR`, supported formats), install/run, keymap, known limits.
- [ ] Use noctua for 30 minutes as your only music control. Write down every annoyance.
- [ ] Retro with the agent: what was hardest, which Rust concept finally "clicked", what you'd rewrite.
- [ ] Pick one item from "Stretch" in `AGENTS.md` for after day 15.

## Guiding questions
1. Your popup is drawn over the main view. In what order do you render, and why does `Clear` matter?
2. Which clippy lint surprised you most? What did it teach you?
3. Where is the code you're least proud of? What would a cleaner version look like (describe it, don't write it yet)?
4. If someone else cloned the repo tomorrow, what in the README would they still be missing?

## Self-check
- `cargo clippy`, `cargo fmt --check` and `cargo test` are all clean.
- A friend could set up and run noctua from the README alone.
- 🎉 You shipped a Rust TUI in 15 days.

## Notes
