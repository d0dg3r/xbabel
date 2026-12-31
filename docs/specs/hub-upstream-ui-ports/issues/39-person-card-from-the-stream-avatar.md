# 39: The avatar in the stream opens the person card

**What to build:** A click on the avatar beside a message opens the card of that **Person**. Hovering does nothing. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 16](16-owner-decisions.md)).

**Blocked by:** the Today loop on `main` (same stream file)

**Touches:** `crates/xbabel-app/src/controller/people`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `docs/specs/people/spec.md`

**Status:** ready-for-agent

**Upstream:** `c3b865bf`

- [ ] **Hub**: opening the card from a message shows the **Person** of its author, on the **Account** of that **Conversation** or **Channel**.
- [ ] **Hub**: the open stream stays open, and closing the card returns to it.
- [ ] **Hub**: an author the **Hub** knows no **Person** for opens no card and shows no error.
- [ ] `ui_*.rs` seam: the avatar in the stream calls the **Hub** on click, not on hover.
- [ ] The people spec names the avatar in the stream among the places that open the card.
