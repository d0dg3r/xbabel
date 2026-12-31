# 16: Owner decisions on new surfaces

**What to build:** A yes or no from the owner for each question. A yes becomes its own ticket or spec; a no is noted here.

**Blocked by:** None (can start immediately)

**Touches:** none (owner decision)

**Status:** done

- [x] **Copy message text** (`2d3cb4b3`). Today only a **CodeBlock** can be copied. Recommended: yes, as «Text kopieren» in the existing action bar. Small. Free text selection in the stream would be a separate, large step.
- [x] **Person card on hover** (`c3b865bf`). The [people spec](../../people/spec.md) names where the card opens; hover is not among them. Recommended: no hover, but a click on the avatar in the stream opens the card.
- [x] **Arabic and Hebrew** (`bf9f97f2`, `e3e11917`). Wrapped lines probably read in the wrong order. The repair sits in the UI toolkit, which we use as published. Recommended: wait for a toolkit release instead of keeping a fork, unless you write with people in these languages.
- [x] **`msteams:` links from other applications** (`3a639aad`). Needs a registered link handler and a channel to the running **Hub**, which does not exist. Recommended: not now; look at it again after ticket 13.

## Decisions

Decided by the owner on 2026-12-31.

- **Copy message text:** yes, [ticket 38](38-copy-message-text.md).
- **Person card:** no hover; a click on the avatar in the stream, [ticket 39](39-person-card-from-the-stream-avatar.md).
- **Arabic and Hebrew:** wait for a toolkit release. No fork, no ticket.
- **`msteams:` links from other applications:** yes, against the recommendation, [ticket 40](40-msteams-links-from-other-applications.md).
