# 01: An edit keeps the content

**What to build:** Saving an edit of a Teams Org message never removes content from it.

**Blocked by:** none

**Touches:** `crates/xbabel-teams/src/org_chat/`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/chats/message_actions.rs`

**Status:** ready-for-agent

- [ ] Teams Org **Provider** (`xbabel-teams`): a message with a mention, image, **CodeBlock**, file, card or table is read with `edit_locked`; plain text, formatting, links and emojis are not.
- [ ] Teams Org **Provider**: a reply is not locked and names the user's own words (`own_text`).
- [ ] Teams Org **Provider**: an edit of a reply writes the quote as it was, with the new words.
- [ ] Teams Org **Provider**: if the stored message holds content the words cannot carry, the edit writes nothing and returns an error.
- [ ] Teams Org **Provider**: an emoji is written back as its character.
- [ ] **Hub**: «Bearbeiten» on a reply puts only the own words into the composer.
- [ ] **Hub**: a message with `edit_locked` offers no «Bearbeiten»; its other actions stay.
- [ ] **Hub**: a refused edit shows a catalog sentence in German and English and keeps the typed text.
- [ ] Headless test at the seam each checkbox names.
