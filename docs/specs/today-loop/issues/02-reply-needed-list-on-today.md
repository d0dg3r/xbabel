# 02: Reply-needed list on Today

**What to build:** **Today** shows one scrollable list of rows that need a reply. Every unread Direct **Conversation** is on it. A Group, **MeetingChat**, or **Channel** is on it only when its **Provider** mention or reply-to-the-user flag is true and unread remains. Missing flags keep that row off **Today**. An `@word` in the latest line does not count. The list follows last activity, has no cap of five, and follows the active **Context**.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/ui_calendar/today.rs`

**Status:** done

Prototype state the **Hub** model must express (`spikes/today-loop`):

```
replyNeeded(row):
  Direct -> unread
  Group | MeetingChat | Channel -> unread AND providerMentionOrReply
```

- [x] **Hub**: every Direct **Conversation** with `unread_count > 0` in the active **Context** is on the **Today** reply-needed list.
- [x] **Hub**: a Group, **MeetingChat**, or **Channel** with unread and no **Provider** mention or reply flag stays off **Today**. The same row still counts on its browse list.
- [x] **Hub**: a Group, **MeetingChat**, or **Channel** with unread and a fixture flag true appears on the list. Flags default false. This ticket adds no **Provider** fetch.
- [x] **Hub**: an `@word` in the latest line of a Group, **MeetingChat**, or **Channel** does not put that row on **Today**.
- [x] **Hub**: the list is one list, ordered by last activity, newest first. A row without a timestamp sorts after those with one, then by title.
- [x] **Hub**: a sixth reply-needed row stays on the list. There is no cap of five and no «Alle Chats» jump to Chats.
- [x] **Hub**: Work hides Personal rows; Personal hides Work rows; All shows both.
- [x] **Hub**: each row exposes title, Direct / Group / **MeetingChat** / **Channel** mark, **Account**, **Context**, and latest line.
- [x] **Hub**: with nothing that needs a reply, the list stays and says nothing needs a reply.
- [x] **Hub**: the **Today** view paints that list. A shell test names the Today view.
- [x] Headless test at the seam each checkbox names. Fixture flags live on the **Hub**; no live **Provider** mention fetch.

## Comments

- 2026-12-31 (agent): Closed on this Phoenix machine with the Ticket-12 path. Full `./scripts/quality-gate.sh` still runs `calling --test dmabuf_loopback`, which hangs the Radeon 780M. Remainder green: fmt, workspace tests excluding `calling`, `calling --lib`, named calling tests except `dmabuf_loopback` and the two red `pipewire_dmabuf` encoder tests, `video_loopback` (4 passed), `xbabel-app --check`, workspace clippy, screenshot fixtures, guardrails. `pipewire_dmabuf` is red on `feat/today-loop` `70ab65e7` as well: encoder returns `-1` instead of `1` in `linear_vpp_and_to_i420_failure_drops_single_frame_without_software_fallback` and `pipewire_dmabuf_stream_live_negotiation_and_fallback`. Ticket 02 touches no calling files. Last hang today: 00:01:07, `dmabuf_loopback`.
