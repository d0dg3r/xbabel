# 21: Account card errors as one localized sentence

**What to build:** On a German **Hub**, the Teams Org **Account** card in **Settings** shows the raw browser text in English: «browser protocol error: page script failed: SecurityError: Failed to read the 'localStorage' property …». Ticket 15 fixed this kind of text above Chats, Groups, **Channels** and **Calls**, but the **Account** card still shows it raw. The card shows one localized sentence per failure kind instead. It names the **Provider** in plain words and says what the user can do: sign in again, or open the window. Reuse ticket 15's `StatusErrorKind` classification where it fits. The raw text goes only to the log, once per change. The **Channels** status line also says «Bereits geladene Chats». On **Channels**, the sentence names **Channels**. Found by ticket 14's screenshot run.

**Blocked by:** 20

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/chats/status_error.rs`, `crates/xbabel-app/src/controller/interface_language/copy_status_error.rs`, a sibling of `crates/xbabel-app/src/controller/settings_accounts.rs` (frozen), `crates/xbabel-app/src/ui_settings/accounts.rs`

- [ ] **Hub** (account card error): an **Account** error set from a raw browser or **Provider** text yields a localized sentence in German and English. The raw text never appears in it.
- [ ] **Hub** (Channels wording): the status sentence shown on **Channels** names **Channels**, not Chats, in both languages.
- [ ] The raw text is logged once per change, not on every frame.
- [ ] `ui_settings/accounts.rs` draws the Hub sentence (shell test).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments
