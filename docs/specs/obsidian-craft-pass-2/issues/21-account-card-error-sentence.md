# 21: Account card errors as one localized sentence

**What to build:** On a German **Hub**, the Teams Org **Account** card in **Settings** shows the raw browser text in English: «browser protocol error: page script failed: SecurityError: Failed to read the 'localStorage' property …». Ticket 15 fixed this kind of text above Chats, Groups, **Channels** and **Calls**, but the **Account** card still shows it raw. The card shows one localized sentence per failure kind instead. It names the **Provider** in plain words and says what the user can do: sign in again, or open the window. Reuse ticket 15's `StatusErrorKind` classification where it fits. The raw text goes only to the log, once per change. The **Channels** status line also says «Bereits geladene Chats». On **Channels**, the sentence names **Channels**. Found by ticket 14's screenshot run.

**Blocked by:** 20

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/chats/status_error.rs`, `crates/xbabel-app/src/controller/interface_language/copy_status_error.rs`, a sibling of `crates/xbabel-app/src/controller/settings_accounts.rs` (frozen), `crates/xbabel-app/src/ui_settings/accounts.rs`

- [x] **Hub** (account card error): an **Account** error set from a raw browser or **Provider** text yields a localized sentence in German and English. The raw text never appears in it.
- [x] **Hub** (Channels wording): the status sentence shown on **Channels** names **Channels**, not Chats, in both languages.
- [x] The raw text is logged once per change, not on every frame.
- [x] `ui_settings/accounts.rs` draws the Hub sentence (shell test).
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Done on `ticket/obsidian-craft-pass-2-21`. `error_banner_for_account` moved to `controller/settings_accounts/error_sentence.rs` (`settings_accounts.rs` ceiling 1713 → 1672). A Teams start error the catalog does not know becomes the new `StatusErrorKind::SessionFailed` sentence («Die Sitzung von Teams meldet einen Fehler. Öffne das Fenster oder melde dich neu an.» / «The Teams session reported an error. Open the window or sign in again.»); known texts keep their catalog sentence, a missing token keeps ticket 13's sign-in sentence. `log_status_error_change` also logs each changed raw **Account** card error once (`xbabel-account-error`). On **Channels**, `status_error_sentence` names «Kanäle» / «Channels» for all three kinds; Chats, Groups and Calls keep «Chats». Hub tests in `controller/settings_accounts_tests/error_sentence.rs` and `controller/tests/status_error.rs`, shell scan in `controller/tests/settings_shell.rs`. Not changed: the Teams-Sessions row in `ui_settings/studio.rs` still draws `teams_start_status` raw (outside this ticket's Touches).
