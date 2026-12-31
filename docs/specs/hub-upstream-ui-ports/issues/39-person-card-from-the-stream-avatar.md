# 39: The avatar in the stream opens the person card

**What to build:** A click on the avatar beside a message opens the card of that **Person**. Hovering does nothing. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 16](16-owner-decisions.md)).

**Blocked by:** the Today loop on `main` (same stream file)

**Touches:** `crates/xbabel-app/src/controller/people`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `docs/specs/people/spec.md`

**Status:** done

**Upstream:** `c3b865bf`

- [x] **Hub**: opening the card from a message shows the **Person** of its author, on the **Account** of that **Conversation** or **Channel**.
- [x] **Hub**: the open stream stays open, and closing the card returns to it.
- [x] **Hub**: an author the **Hub** knows no **Person** for opens no card and shows no error.
- [x] `ui_*.rs` seam: the avatar in the stream calls the **Hub** on click, not on hover.
- [x] The people spec names the avatar in the stream among the places that open the card.

**Notes**

- The author is matched by the id the **Provider** gives, through their Direct **Conversation** on the same **Account**. A colleague the user never wrote to opens no card: the **Hub** knows no address of theirs.
