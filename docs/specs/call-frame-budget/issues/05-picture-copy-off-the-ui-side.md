# 05: Picture copy off the UI side

**What to build:** Only if ticket 02 shows the byte copy or the BGRA conversion as a cost: move the copy and conversion of pictures off the UI side, so the main loop only swaps in finished images. Otherwise close as `wontfix` with the numbers from ticket 02. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/call_pictures.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`

**Status:** ready-for-agent

- [ ] Either the ticket is `wontfix` with the quoted numbers from ticket 02, or:
- [ ] `CallPictures` test: a finished image handed in from the background is shown, and the image it replaces is dropped through `ImageDropHook`.
- [ ] No picture bytes are cloned on the UI side for a stream that is drawn.
