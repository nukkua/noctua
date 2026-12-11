# Day 9: Threads and channels

**Goal:** the UI opens instantly even with a big library, and when a song ends the next one starts by itself.
**Time:** about 2h. New concept day: read carefully.

## Read
1. The Rust Book, ch 16.1 "Using Threads": https://doc.rust-lang.org/book/ch16-01-threads.html
2. The Rust Book, ch 16.2 "Message Passing": https://doc.rust-lang.org/book/ch16-02-message-passing.html
3. `std::sync::mpsc`: https://doc.rust-lang.org/std/sync/mpsc/index.html (look at `try_recv`)
4. crossterm `event::poll`: https://docs.rs/crossterm/latest/crossterm/event/fn.poll.html
5. `rodio::Sink::empty`: https://docs.rs/rodio/latest/rodio/struct.Sink.html

## Tasks
- [ ] Time your scan on a big folder (copy your music a few times, or point it at a large folder). How long does the UI stay black before it opens?
- [ ] Move the scan to a background thread that sends tracks over a channel as it finds them.
- [ ] In the main loop, replace the blocking `event::read()` with `event::poll(timeout)` then `read()` only if there is an event.
- [ ] Each loop turn, drain the channel with `try_recv` and add the tracks to `app.library`. Show "scanning…" in the status bar until the thread is done. How do you know it's done?
- [ ] Each loop turn, check whether the sink is empty while a song should be playing. If so, play the next track.
- [ ] Decide what the thread sends: `Track`, `Vec<Track>`, or an enum with a "done" variant? Errors must reach the status bar.
- [ ] Quit with `q` during a scan. Does the program exit right away, or does the thread keep it alive?

## Guiding questions
1. Why can't the background thread just push into `app.library` directly? What does the compiler say if you try?
2. What does `move` do on the thread closure? What gets moved into it?
3. `recv` vs `try_recv`: which one would freeze your UI, and why?
4. What timeout did you pick for `poll`? What happens to CPU usage at 0ms? At 1000ms, what happens to key responsiveness and to the gap between songs?
5. Tracks arrive in folder order, but you sorted them on Day 4. When do you sort now?
6. When `main` returns, what happens to the background thread?

## Self-check
- noctua opens immediately and the library fills in while you watch.
- Songs play one after another without a key press. `top`/`htop` shows noctua is not burning a CPU core.

## Notes
