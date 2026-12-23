# 05: Stream pictures use bounded memory

**What to build:** Pictures in the stream take only the memory they need. A crafted picture is refused, and pictures not seen for a while are released.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/ui_calendar/chat_media.rs`, `crates/xbabel-app/src/ui_calendar/chat_media/` (new), `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

**Upstream:** `a0bff188` (animation memory), `14f2b0f0` (picture part)

- [ ] Shell picture check (pure function): a picture whose width × height × frames needs more than 256 MiB decoded is refused before it is decoded. GIF and WebP count every frame.
- [ ] Shell picture check: a file with a broken or missing header is refused.
- [ ] **Hub** UI: a refused picture shows the failed mark a failed download shows today.
- [ ] Shell picture check: an accepted still picture is scaled down to what the stream shows at the current display scale. A small one is never enlarged.
- [ ] **Hub** UI: checking and scaling run off the UI side.
- [ ] Shell picture cache: it holds at most a fixed number of bytes and releases the pictures unused for the longest time, including their renderer memory. The pictures of the open **Conversation** stay.
- [ ] **Hub**: opening a **Conversation** whose picture was released fetches it again.
- [ ] **Hub**: a failed picture is not fetched again on every tick.
- [ ] Headless test at the seam each checkbox names.

## Comments

- `main.rs` is frozen at 1978 lines and may only shrink. The cache is a type of its own.
- GIFs show their first frame today. That stays; moving pictures would need the limit from this ticket first.
