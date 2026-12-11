# noctua

A terminal music player for local files, with vim keybindings. Written in Rust.

> **Status: early development.** The project is scaffolded and the plan is set; features below are the target, built step by step over a 15-day learning plan ([`days/`](days/)). Right now `cargo run` prints a hello world.

## Goal

- Scan a music folder (`mp3`, `flac`, `ogg`, `wav`), read tags and durations
- Play audio natively, no streaming service
- Full-screen TUI: library, queue, now-playing panel, progress bar
- Vim-style modes: normal, `/` search, `:` commands (`:q`, `:vol 50`, `:shuffle`, `:repeat`)

## Stack

| Concern | Crate |
|---------|-------|
| Errors | [`anyhow`](https://docs.rs/anyhow) |
| Folder scan | [`walkdir`](https://docs.rs/walkdir) |
| Tags + duration | [`lofty`](https://docs.rs/lofty) |
| Audio | [`rodio`](https://docs.rs/rodio) |
| TUI | [`ratatui`](https://ratatui.rs/) + [`crossterm`](https://docs.rs/crossterm) |

Crates are added as each feature lands, so `Cargo.toml` only lists what is in use.

## Run

```sh
cargo run
```

Linux needs ALSA headers and `pkg-config` once audio lands (`alsa-lib`, `libasound2-dev` or `alsa-lib-devel`).
The music folder comes from `NOCTUA_MUSIC_DIR`, falling back to `$HOME/Music`.

## Planned keymap

| Key | Action |
|-----|--------|
| `j` / `k`, `gg` / `G` | move in list / jump to top, bottom |
| `Enter` | play selected |
| `space` | play / pause |
| `]` / `[` | next / previous track |
| `h` / `l` | seek -10s / +10s |
| `+` / `-` | volume |
| `a` / `A` | play next / play later |
| `1` / `2` | library / queue view |
| `/` | search |
| `:` | command mode |
| `?` | help |
| `q` | quit |

## Why

A hands-on way to learn Rust: ownership, modules, error handling, threads and channels, and testing, applied to a real app with files, audio and a terminal UI.
