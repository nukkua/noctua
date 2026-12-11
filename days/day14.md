# Day 14: Progress bar, seek, error handling

**Goal:** a live progress bar, `h`/`l` seeking, and an app that survives a missing folder, broken files or no sound device.
**Time:** about 2h.

## Read
1. `Gauge` and `LineGauge`: https://docs.rs/ratatui/latest/ratatui/widgets/struct.Gauge.html · https://docs.rs/ratatui/latest/ratatui/widgets/struct.LineGauge.html
2. `rodio::Sink::get_pos` and `try_seek`: https://docs.rs/rodio/latest/rodio/struct.Sink.html
3. `std::time::Duration` (`saturating_sub`, `from_secs`): https://doc.rust-lang.org/std/time/struct.Duration.html
4. anyhow chain of causes (`{:#}` formatting): https://docs.rs/anyhow/latest/anyhow/struct.Error.html#display-representations

## Tasks
- [ ] Draw a `Gauge` (or `LineGauge`) under the now-playing info with `1:23 / 3:45` as its label: position from the sink, duration from your `Track`.
- [ ] `h` → seek back 10s, `l` → seek forward 10s. Don't go below 0 or past the end.
- [ ] `try_seek` can fail for some formats. Try seeking in each format you have. Show the failure in the status bar.
- [ ] Error audit: point `NOCTUA_MUSIC_DIR` at a missing folder, an empty folder and a folder with a truncated/corrupt file (`head -c 50000 song.mp3 > broken.mp3`). For each, the app must keep running and show a clear message. Errors should clear when things work again.
- [ ] If no audio output device can be opened, print a helpful message and exit *before* the TUI starts.

## Guiding questions
1. `Gauge::ratio` takes an `f64` between 0 and 1. What happens when duration is 0 (nothing playing, or a file lofty couldn't time)?
2. What's the difference between showing `{}` and `{:#}` of an `anyhow::Error`? Which is better for a one-line status bar?
3. When should an error message disappear: on the next keypress, on the next successful action, after N seconds?
4. Why check the audio device before starting the TUI instead of inside it?
5. Seeking back 10s at 0:04: which `Duration` method avoids a panic?

## Self-check
- The bar moves while music plays; `h`/`l` jump and the bar follows.
- None of the failure cases crash or mess up the terminal.

## Notes
