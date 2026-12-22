# 02: Offline boot, reauth, duplicate, Slack sentences

**What to build:** An existing Slack **Account** whose stored token is not a classic user token, or whose `auth.test` has no user id, stays in **Settings**, shows Offline, and shows the reconnect sentence. Reauth proves the new token, rewrites ids, replaces the live **Provider**, and starts a background list refresh. A second Slack **Account** with the same team id and user id is refused. **Chats**, **Gruppen**, and **Settings** show Slack sentences for token type, missing scope, and list failure. A Matrix list failure keeps its own sentence.

**Blocked by:** 01 Classic user token Session in Settings

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/controller/settings_accounts/reauthentication.rs`, `crates/xbabel-app/src/controller/chats/status_error.rs`, `crates/xbabel-app/src/controller/interface_language/copy_chat_accounts.rs`, `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`

**Status:** ready-for-agent

- [ ] **Hub**: boot restore of a Slack **Account** with an `xapp-` secret, or with `auth.test` lacking a user id, keeps the **Account**, does not treat the **Session** as Connected, and surfaces the reconnect sentence. The **Account** is not deleted.
- [ ] **Hub**: Slack reauth with a classic user token replaces the keyring secret, writes team id, team name, and user id from `auth.test`, attaches a fresh live Slack **Provider** (`add`/`attach` path named in the test), and starts background list refresh. The previous in-memory token is not left attached.
- [ ] **Hub**: Slack reauth with `xapp-`, `xoxb-`, or `xoxe.` leaves the previous secret and **Provider** in place and shows the token-type sentence.
- [ ] **Hub**: adding a Slack **Account** whose `auth.test` team id and user id already belong to an existing Slack **Account** is refused and points at reauth. A different team id or a different user id still adds.
- [ ] **Hub**: Slack `not_allowed_token_type`, `missing_scope`, and list failure appear as Slack catalog sentences on the **Chats** / **Gruppen** status line, in the active **InterfaceLanguage**. The raw Slack payload is not shown.
- [ ] **Settings** shell: the same Slack sentences appear when connect or reauth fails. The test drives the shell display path.
- [ ] **Hub**: a Matrix **Account** list failure still shows the Matrix sentence; the Slack sentence does not replace it when Slack did not fail.
- [ ] Headless test at the seam each checkbox names.
