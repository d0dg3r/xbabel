# 05: Stream pictures use bounded memory

**What to build:** Pictures in the stream take only the memory they need. A crafted picture is refused, and pictures not seen for a while are released.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/ui_calendar/chat_media.rs`, `crates/xbabel-app/src/ui_calendar/chat_media/` (new), `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/main.rs`

**Status:** done

**Upstream:** `a0bff188` (animation memory), `14f2b0f0` (picture part)

- [x] Shell picture check (pure function): a picture whose width × height × frames needs more than 256 MiB decoded is refused before it is decoded. GIF and WebP count every frame.
- [x] Shell picture check: a file with a broken or missing header is refused.
- [x] **Hub** UI: a refused picture shows the failed mark a failed download shows today.
- [x] Shell picture check: an accepted still picture is scaled down to what the stream shows at the current display scale. A small one is never enlarged.
- [x] **Hub** UI: checking and scaling run off the UI side.
- [x] Shell picture cache: it holds at most a fixed number of bytes and releases the pictures unused for the longest time, including their renderer memory. The pictures of the open **Conversation** stay.
- [x] **Hub**: opening a **Conversation** whose picture was released fetches it again.
- [x] **Hub**: a failed picture is not fetched again on every tick.
- [x] Headless test at the seam each checkbox names.

## Comments

- `main.rs` is frozen and may only shrink. The cache is a type of its own.
- GIFs show their first frame today. That stays; moving pictures would need the limit from this ticket first.
- Budget: 64 MiB, about 90 pictures at display scale 1 and 23 at scale 2. The pictures of the open **Conversation** stay even when they alone exceed it.
- Only one picture decodes at a time, so its peak is not multiplied by the pictures of a **Conversation**. The decoder may hold copies, so the peak of one picture at the limit is above 256 MiB.
- A display with a larger scale fetches scaled-down pictures again; the old version stays until the new one is there.
- A GIF or WebP over the limit is refused as a whole, although only its first frame would show.
- A photo with a rotation mark now also gets an upright frame; before, only its pixels were turned.
- If that second fetch fails, the picture stays less sharp until it is released.
