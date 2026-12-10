# 04: The `screenshot-fixtures` feature and the `chat-open` screen state

**What to build:** A build with the cargo feature `screenshot-fixtures` attaches a fixture chat **Provider** to the first Teams Org **Account** of the configuration when the **Hub** starts with a fixture screen state. It goes through `HubController::attach_chat_provider`, the same method a live session uses, before `apply_named_screen_state` runs. The screen state `chat-open` then opens Chats with the Direct **Conversation** with Anna Example, its messages in the stream, and the **Context** Inspector open. The fixture holds about eight messages from this morning with one reaction, one quoted reply, one **CodeBlock** and one link with a preview title, in English or German following the **InterfaceLanguage**. **Participant** e-mails use `example.com`. In a build without the feature, `chat-open` is an unknown name: logged once and ignored. A guardrail keeps the feature out of release builds. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/Cargo.toml`, `crates/xbabel-app/src/controller/screen_state.rs`, `crates/xbabel-app/src/controller/screenshot_fixture/` (new), `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/main.rs`, `scripts/check-agent-guardrails.sh`

**Status:** done

- [x] With the feature, after the fixture is attached through `attach_chat_provider` and `chat-open` is applied, `HubController` is in Chats with Anna's Direct **Conversation** open, the fixture messages in its stream (including the reaction, the quoted reply, the **CodeBlock** and the link), and the **Context** Inspector open.
- [x] With **InterfaceLanguage** English the fixture messages are English; with German they are German. Tested on `HubController`.
- [x] Applying `chat-open` writes nothing to the configuration and nothing to the store. Tested on `HubController`, extending the existing «writes nothing to the config» test.
- [x] With no Teams Org **Account** in the configuration, `chat-open` attaches nothing, logs one line and leaves the **Hub** at its launch section. Tested on `HubController`.
- [x] Without the feature, `chat-open` is an unknown screen state: logged once, ignored, **Hub** at its launch section. Tested on `HubController` in the default build.
- [x] `main.rs` attaches the fixture before it applies the screen state, only in a build with the feature.
- [x] `scripts/check-agent-guardrails.sh` fails when the PKGBUILD, the release workflow or the app crate's default features turn on `screenshot-fixtures`, and is green on this branch.
- [x] The new controller code reads no wall clock of its own (the controller wall-clock guardrail stays green); fixture timestamps come from the **Hub**'s clock.

## Comments

- Done on `ticket-readme-screenshots-04`. Seams: `controller/screenshot_fixture/tests.rs` (feature build), `controller/screen_state.rs` tests (default build, and the shared «writes nothing» helper that now also reads the store back), `controller/tests/screen_state_shell.rs` (main.rs order), `scripts/test-guardrail-dev-fixtures.sh` (guardrail).
- Beyond `Touches`: `process_cmd.rs` takes `system_language_code` so frozen `main.rs` shrinks (2031 → 2027, ceiling updated); `scripts/cargo-test-one.sh` takes `XBABEL_TEST_FEATURES`; `scripts/quality-gate.sh` runs the dev-fixture tests and clippy with the feature; new `scripts/lib/dev-fixtures-off.sh`.
- The Hub shows no link preview title in the stream today; the fixture **Provider** answers `preview_link` with the title for its link.
