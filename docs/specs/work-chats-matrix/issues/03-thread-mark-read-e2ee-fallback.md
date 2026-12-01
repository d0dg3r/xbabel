# 03: Thread latest page + mark-read + E2EE fallback

**What to build:** Opening a Matrix **Conversation** loads the latest message page when the **Session** is up, marks read, and surfaces an Element fallback when the room is encrypted but undecryptable.

**Blocked by:** 02 — Unified Conversation list

**Status:** done

- [x] `latest_messages` / `mark_read` work through the Hub seam with a fake Matrix provider.
- [x] Offline **Session** keeps the cached list; history waits until connected.
- [x] Undecryptable E2EE conversations expose a clear fallback signal (no silent drop).
