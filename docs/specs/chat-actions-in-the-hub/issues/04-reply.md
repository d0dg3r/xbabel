# 04: Reply with a quote

**What to build:** «Antworten» shows the quoted message above the composer; Enter sends `send_reply` (C3). See [spec](../spec.md).

**Blocked by:** 01, 02

**Touches:** `crates/xbabel-app/src/controller/chats/message_actions.rs`

**Status:** done

- [x] Reply mode shows «Antwort an <Name>: <Anfang>».
- [x] `submit_open_composer` in reply mode calls the **Provider**'s `send_reply` with the message id and the first 80 characters.

## Comments

Done. «Antwort an <Name>: <first 80 characters>» above the composer; Enter calls the **Provider**'s `send_reply`. Not checked live: how Teams shows the quote.
