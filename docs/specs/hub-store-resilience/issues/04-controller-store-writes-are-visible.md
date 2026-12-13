# 04: Failed cache writes in the controller are visible

**What to build:** Every dropped result of a cache write in controller code (`let _ = self.store.…`) becomes an error **DiagnosticEvent** and a pending **Hub** line that the shell status line shows (audit A5). A guardrail rejects a new dropped store write in the controller. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/store_failure.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/controller/chats/conversation_actions.rs`, `crates/xbabel-app/src/controller/chats/archive_walk.rs`, `crates/xbabel-app/src/controller/chats/open_send.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/directory.rs`, `crates/xbabel-app/src/controller/today_news.rs`, `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/ui_stage.rs`, `scripts/check-agent-guardrails.sh`, `scripts/guard-allowlists/`

**Status:** done

- [x] `HubController`: with a store whose **Conversation** write fails, marking a **Conversation** read leaves an error **DiagnosticEvent** (subsystem `xbabel_app`, code naming the write) and one pending **Hub** line in the active **InterfaceLanguage**.
- [x] `HubController`: the same holds for a news read state write and an archive walk write.
- [x] Shell: the function the shell tick calls moves the pending **Hub** line into the shell status line.
- [x] Guardrail: `scripts/check-agent-guardrails.sh` fails on a new `let _ = self.store.…` line in `crates/xbabel-app/src/controller/` that is not in the allowlist, and passes on the tree after this ticket.

## Comments

- 2026-12-13: Done. `HubController::note_store_write(code, result)` (in `controller/store_failure.rs`) records an error **DiagnosticEvent** (subsystem `xbabel_app`, `code` = the store method, fixed message without the store's own text) and keeps one pending line; `take_store_failure_notice` words it in the active **InterfaceLanguage**, and the shell tick moves it into the status line. All 21 `let _ = self.store.…` sites in the controller go through it; the news read writes (`set_news_item_read`, `mark_news_items_read`) still return their error and now also note it. `persist_config` notes its own failure (`code=save_config`), so a `let _ = self.persist_config()` is no longer silent. Test double: `controller/tests/write_refusing_store.rs`. Tests `a_refused_conversation_write_…`, `a_refused_news_read_state_write_…`, `the_shell_tick_moves_a_failed_write_…` and `archive_walk::a_finished_walk_whose_cache_write_fails_…` went RED (with the failure dropped again) then GREEN. Guardrail: «dropped write in the Hub controller and views» with `scripts/guard-allowlists/dropped-writes.txt`; a probe line made it fail.
