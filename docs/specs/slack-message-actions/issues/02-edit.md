# 02: Edit an own message

**What to build:** «Bearbeiten» on an own Slack message puts its text into the composer; Enter saves the edit.

**Blocked by:** 01 Show and set reactions

**Touches:** `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-app/src/controller/chats/message_actions.rs`

**Status:** done

- [x] Slack **Provider** (`xbabel-slack`): an edit sends `chat.update` with channel, `ts`, and text, with `&`, `<`, and `>` escaped.
- [x] Slack **Provider**: a message Slack marks as edited carries the edited mark.
- [x] **Hub**: an own Slack message offers «Bearbeiten»; a message of someone else does not.
- [x] **Hub**: an own Slack message with a mention or a labelled link does not offer «Bearbeiten»; its reactions stay.
- [x] **Hub**: saving updates the line after the background refresh and shows the edited mark. «Abbrechen» sends nothing.
- [x] **Hub**: a failed edit keeps the old line, keeps the typed text, and shows the error.
- [x] **Hub**: editing on Teams stays unchanged.
- [x] Headless test at the seam each checkbox names.

## Comments

- «Bearbeiten» is also not offered where saving the shown words would lose something (`ChatLine::edit_locked`, set by the Slack **Provider**): any `<…>` form other than a bare web link (user, group, channel and broadcast mentions, dates, labelled links, phone links), a code fence, a message without text (a file alone), and blocks other than `rich_text`.
- `chat.update` also sends `parse=none`. Its default `client` would turn a typed «@channel» or «#name» into a mention. `none` also stops Slack linking addresses, so the edit writes each bare `http(s)` address as `<address>`. `chat.postMessage` is sent without `parse` and links addresses itself.
- A `<mailto:…>` link, and a web link that could not be written back as the same link, lock the edit. So do a file and any message `subtype`.
- Owner-approved follow-up in the same change: `chat.postMessage` escapes `&`, `<`, and `>` through the same function as the edit.
- Saving keeps the words. Rich formatting Slack held only in a `rich_text` block, such as a list, reads afterwards as the text shows it.
