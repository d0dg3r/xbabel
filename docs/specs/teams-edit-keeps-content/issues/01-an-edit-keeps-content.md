# 01: An edit keeps the content

**What to build:** Saving an edit of a Teams Org message never removes content from it.

**Blocked by:** none

**Touches:** `crates/xbabel-teams/src/org_chat/`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/chats/message_actions.rs`

**Status:** done

- [x] Teams Org **Provider** (`xbabel-teams`): a message with a mention, image, **CodeBlock**, file, card or table is read with `edit_locked`; plain text, formatting, links and emojis are not.
- [x] Teams Org **Provider**: a reply is not locked and names the user's own words (`own_text`).
- [x] Teams Org **Provider**: an edit of a reply writes the quote as it was, with the new words.
- [x] Teams Org **Provider**: if the stored message holds content the words cannot carry, the edit writes nothing and returns an error.
- [x] Teams Org **Provider**: an emoji is written back as its character.
- [x] **Hub**: «Bearbeiten» on a reply puts only the own words into the composer.
- [x] **Hub**: a message with `edit_locked` offers no «Bearbeiten»; its other actions stay.
- [x] **Hub**: a refused edit shows a catalog sentence in German and English and keeps the typed text.
- [x] Headless test at the seam each checkbox names.

## Comments

- Plain inline formatting (bold, italic, strikethrough, lists, headings, a quote block that is not a reply) does not lock the edit and is lost on saving, as before. A link whose label was changed is left behind, as before.
- Inline code counts as a **CodeBlock** here, because the stream shows it as one.
- A custom emoji and an emoji image without a character lock.
- The allow list also covers Teams Personal reading; its edit is not researched and still fails openly.
- The **Hub** checkbox «offers no Bearbeiten» was already true through `edit_locked`; its test guards it.
