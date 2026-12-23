# Coding Standards (review axis)

Read during `/code-review`, not during every implement turn. Mechanical bans belong in `scripts/check-agent-guardrails.sh` and CI — this file is for **judgement calls**.

## Hub seam vs Provider seam

When a ticket or user story names the **Hub** (lists, send, Channel open, Call surface, directory Jump, errors in the shell), the acceptance test must exercise a **HubController / Hub UI** seam. A green Provider-only test does **not** close that checkbox.

Provider-crate tests are fine for pure library behaviour the Hub does not yet expose — but then the ticket checkbox must name the Provider, not the Hub.

## Glossary in prose

Specs and tickets use `GLOSSARY.md` terms (`Conversation`, `Channel`, …). Do not write casual «thread» when you mean Conversation or Channel — reviewers treat that as Spec drift that trains implementers to invent `thread_id`.

Hub UI still has legacy `open_thread` / `OpenThread` names for the open Conversation/Channel view — do not add new `thread_id` fields in `xbabel-core`; renaming the Hub surface is a separate expand–contract.

## Module shape

A file has one reason to open it. The ceiling, the frozen list, and the sibling for the next change live in [`docs/agents/file-shape.md`](docs/agents/file-shape.md) and [`docs/agents/code-matrix.md`](docs/agents/code-matrix.md). `./scripts/check-agent-guardrails.sh` enforces the ceiling. A split that invents a trait or renames a method is out of scope. A file under the ceiling stays whole until a second reason is already there (list, send, schedule).

## No waiting on the UI side

No network call, Teams **Session** page read or OS keyring read runs on the UI side of the **Hub**: not on the one-second tick, and not in a callback that a background job or a click runs on the window. The **HubController** starts the work in the background and applies the finished result on a later tick (begin / pending / take). A `run_on_runtime`, `block_on`, synchronous HTTP or DevTools call, or an OS keyring read reached from the tick, a live event, a sync callback or a click handler is a Standards fail, even when it carries a timeout. The same holds for starting a process and waiting until it is ready (a Chromium DevTools page target, a port that answers) and for sleep-based polling of a process or file: the begin spawns and returns, readiness is taken on a later tick (prior art: `TeamsSessionManager::begin_session_start` / `take_session_starts`). A keyring write stays allowed when it happens only on change (the Graph access token). `scripts/dev/frame-budget.sh` (`docs/agents/frame-budget.md`) is the check; a gap over 100 ms outside drawing is the symptom. Prior art: `controller/teams_graph_tokens.rs`, `controller/hub_sync.rs`, the Org **Presence** reads in `org_presence.rs`.

Chat actions follow the same rule (ADR-0038). The **HubController** starts a send, mark read, edit, delete, reaction, GIF, card action, **ScheduledMessage** or older-messages load through the chat action pair (`ChatProvider::begin_chat_action` / `take_finished_chat_actions`) and loads the latest messages through `begin_background_latest_messages` / `take_background_latest_messages`. A **Provider** that answers «not started» gets no blocking call instead: a send shows as a not-sent **PendingMessage**, a load as could not load, another action fails as unsupported. Slack, Matrix, Nextcloud Talk and IPC plugins keep their blocking methods behind the one Hub-side wrapper, `controller/chats/blocking_provider_worker.rs`, which runs them on its own worker. Prior art: `controller/chats/pending_messages.rs`, `open_history.rs`, `conversation_actions.rs` and that wrapper. `./scripts/check-agent-guardrails.sh` fails on a direct call to a blocking chat method (`send_text`, `mark_read`, `open_stream`, `latest_messages`, …) in a controller or `ui_*.rs` file outside tests and `scripts/guard-allowlists/chat-blocking-calls.txt`.

## Visible copy

The catalog key is a stable code (`settings_shown_message` matches a code, then returns the active **InterfaceLanguage** sentence). The German sentence is output, not the key. A test that only calls the leaf formatter does not prove the shell path. When the shell shows the sentence, one test calls that display function and expects the English sentence for an English Hub.

An OAuth browser page uses the product name of the **Account** that opened it. A Slack connect page says Slack. A Google Calendar connect page says Google Calendar.

Visible text never shows a compound glossary identifier (a CamelCase term such as **CalendarSource**, **SpeedDial**, **HubBackup**, **NewsFeed**, **DraftProposal**, **MeetingStage**) or a raw id (a **Provider** account id of the form `provider:kind:n`, an iCal UID). It uses plain words in the active **InterfaceLanguage**. Glossary terms that are plain words (**Person**, **Call**, **Channel**, **Context**) stay allowed. Allowed: «Kurzwahl speichern» / «Save speed dial». Forbidden: «SpeedDial speichern», «Sources: teams:org:4 (Work)». `./scripts/check-agent-guardrails.sh` scans the string literals of the Hub controller catalog sources for both patterns, with no exception list.

A method that takes **InterfaceLanguage** and returns user-visible text must use that language. Ignoring the parameter (`let _ = language`) while always emitting English is a Spec fail on the review axis, even when a German Hub still "works" by accident.

## Hub shell geometry

A chrome or **Settings** pass that changes how the **Hub** is laid out names the geometry as Hub behaviour: which sections show the Calendar Inspector, which columns exist, and that headings are not truncated by a leftover pane. Colour and type roles alone do not close that story. When the geometry stays put, the Spec says so under Out of Scope. Prefer a `HubController` flag test (e.g. inspector visibility per section) over pixel snapshots **when the story is controller state**.

When the Spec/ADR names the Hub `surface` module as the geometry seam (tokens, fill-vs-measure policy, min window — ADR-0020), headless tests on that seam close the geometry checkboxes; do not demand a second `HubController` geometry seam. Content max-measure means fill-available width **capped** by the token (`w_full` + `max_w`), not a fixed forced width. Tickets already on the same effort map (including labelled phase-2 slices) are in-scope for Spec review, not creep.

## Fake transports

Headless fakes are the agreed seam for Teams library work (ADR-0018). Silent `Ok(())` on sync trait methods that claim to mutate observable Hub state is a Spec fail — either drive a transport or fail visibly.
