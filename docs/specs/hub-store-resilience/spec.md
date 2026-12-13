# Feature Spec: Hub Store Resilience

**Status:** ready-for-agent

Wave 0 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md) (findings A1–A8, A26, A30).

## Problem Statement

The **Hub** keeps its configuration in `config.toml` and its cache (**Conversation**s, **UnifiedEvent**s, **Transcript**s, people) in `hub.sqlite`. Today a single bad moment can lose data or stop the **Hub** from starting at all:

1. `config.toml` is written by truncating the file and writing it again. A crash, a full disk or a power cut in between leaves a cut-off file.
2. Start reads the configuration and opens the cache with `expect`. A cut-off or hand-edited `config.toml`, a damaged `hub.sqlite`, or a failed schema step panics before a window opens. Together with (1): one crash while saving, and the **Hub** never starts again. The user sees nothing; the cause is only in `diagnostics.log`.
3. Four top-level fields of the configuration have no default, so a configuration that lacks them (hand-edited, or written by an older build) does not parse.
4. `hub.sqlite` has no busy timeout. `xbabel --mcp` opens the same file for writing, and nothing stops a second **Hub** from starting. A write that meets another writer fails at once with «database is locked».
5. Many writes to the cache and to the configuration drop their result (`let _ = …`). A failed write looks like a successful one: a **Conversation** mark, a news read state, a **Settings** change that is gone after the next start.
6. A **Transcript** whose save fails is dropped without a word. The audio is already gone by then, so the text is lost for good. «Alle Transkripte löschen» and the retention pass drop their errors too, and the retention pass marks itself done before it deletes, so a failed pass waits a full day.
7. **Today** reads the clock twice per paint (once for the slot, once for its actions). When an event starts or ends between both reads, the paint asserts and the **Hub** panics.
8. The Google sign-in waits on a loopback port and gives up on the first connection it accepts. A browser preconnect, a `/favicon.ico` request or any local process makes the sign-in fail at random.

## Solution

- `config.toml` is replaced atomically. The previous file stays as `config.toml.bak`.
- The **Hub** always opens a window. When the configuration does not parse, the **Hub** moves it aside, starts from `config.toml.bak` (or from defaults when that does not parse either) and shows a **StartNotice** that names both files. When the cache cannot be opened, the **Hub** starts with an empty cache in memory, leaves `hub.sqlite` untouched and shows a **StartNotice**.
- A configuration that lacks a top-level field takes that field's default.
- `hub.sqlite` waits up to five seconds for another writer. Only one **Hub** runs per data directory; a second start exits with a message and leaves the first **Hub** alone. `xbabel --mcp` keeps working beside a running **Hub**.
- Every failed write to the cache or the configuration becomes an error **DiagnosticEvent** and a line the user sees in the **Hub**. A guardrail rejects a new dropped result on such a write.
- A **Transcript** whose save fails stays in memory, marked as not saved, and the **Hub** retries the save on its tick. Privacy actions report their errors. The retention pass counts as done only when its deletes succeeded.
- **Today** reads the clock once per paint and never panics while painting.
- The Google sign-in answers unrelated requests with 404 and keeps waiting until the callback with the expected `state` arrives or the time is up.

## Tickets

- [01: Atomic configuration save](issues/01-atomic-config-save.md) (`ready-for-agent`)
- [02: Configuration defaults, recovery and StartNotice](issues/02-config-recovery-and-start-notice.md) (`ready-for-agent`)
- [03: Cache fallback, one Hub per data directory, busy timeout](issues/03-cache-fallback-single-hub-busy-timeout.md) (`ready-for-agent`)
- [04: Failed cache writes in the controller are visible](issues/04-controller-store-writes-are-visible.md) (`ready-for-agent`)
- [05: Failed Settings and UI writes are visible](issues/05-settings-and-ui-writes-are-visible.md) (`ready-for-agent`)
- [06: Unsaved Transcript, privacy errors, retention pass](issues/06-unsaved-transcript-and-privacy-errors.md) (`ready-for-agent`)
- [07: Today paints with one clock read](issues/07-today-paints-with-one-clock-read.md) (`ready-for-agent`)
- [08: OAuth loopback waits for the real callback](issues/08-oauth-loopback-waits-for-the-real-callback.md) (`ready-for-agent`)

## User Stories

1. As a **Hub** user, I want a crash during a save to leave my previous configuration intact, so that I do not lose my **Account**s and **Settings**.
2. As a **Hub** user, I want the **Hub** to keep a copy of the previous configuration, so that a bad save can be undone.
3. As a **Hub** user whose configuration got damaged, I want the **Hub** to open anyway, so that I am not locked out of my calendar and chats.
4. As a **Hub** user whose configuration got damaged, I want to be told what happened and where the damaged file is, so that I can recover or report it.
5. As a **Hub** user whose configuration got damaged, I want the **Hub** to start from the last good copy, so that I keep as much of my setup as possible.
6. As a **Hub** user whose damaged file was moved aside, I want the moved file to stay on disk, so that nothing is deleted behind my back.
7. As a **Hub** user who edited `config.toml` by hand and removed a top-level line, I want the **Hub** to fill in that default, so that my edit does not make the file unreadable.
8. As a **Hub** user whose cache cannot be opened, I want the **Hub** to open with an empty cache, so that I can still use my **Account**s live.
9. As a **Hub** user whose cache cannot be opened, I want `hub.sqlite` left exactly as it was, so that my cached history and **Transcript**s can still be recovered.
10. As a **Hub** user whose cache cannot be opened, I want a notice that says so, so that I understand why my history is missing.
11. As a **Hub** user, I want a second start of the **Hub** to leave the running one alone, so that two **Hub**s do not fight over one cache.
12. As a **Hub** user who starts the **Hub** twice, I want the second start to say that a **Hub** is already running, so that I know where to look.
13. As a **Babelfish** user, I want `xbabel --mcp` to work while the **Hub** runs, so that **DraftProposal**s still arrive.
14. As a **Hub** user, I want a write that meets another writer to wait a moment instead of failing, so that short overlaps do not lose data.
15. As a **Hub** user, I want a failed save of a **Settings** change to be shown, so that I do not believe a change was kept when it was not.
16. As a **Hub** user, I want a failed write to the cache to be shown, so that I know the **Hub** is in trouble before data goes missing.
17. As a developer, I want every failed write to leave an error **DiagnosticEvent**, so that a report from a user shows what failed.
18. As a developer, I want a guardrail that rejects a new dropped result on a store write, so that the problem does not come back.
19. As a **Call** participant, I want a **Transcript** whose save failed to stay in the **Hub**, so that the text is not lost with the audio.
20. As a **Call** participant, I want the **Hub** to retry saving such a **Transcript**, so that it lands in the cache once the cause is gone.
21. As a **Call** participant, I want to see that a **Transcript** is not saved yet, so that I can copy it out if needed.
22. As a **Hub** user, I want «Alle Transkripte löschen» to tell me when deleting failed, so that I do not believe my **Transcript**s are gone when they are not.
23. As a **Hub** user, I want a failed retention pass to run again soon, so that old **Transcript**s do not stay a day longer than I chose.
24. As a **Hub** user, I want **Today** never to crash while it paints, so that a meeting starting at the full hour does not close the **Hub**.
25. As a **Hub** user signing in with Google, I want the sign-in to ignore unrelated requests to its local port, so that it does not fail at random.
26. As a **Hub** user signing in with Google, I want a callback with the wrong `state` to be ignored rather than ending the sign-in, so that another local process cannot cancel it.
27. As a **Hub** user who declines the Google consent, I want the sign-in to end with that answer, so that I do not wait for the timeout.

## Implementation Decisions

- **Atomic configuration save** (`xbabel-store`): `save_config` writes the serialized configuration to a temporary file in the same directory, flushes it to disk, copies the current file (when there is one) to `config.toml.bak`, renames the temporary file over `config.toml` and syncs the directory. A failure before the rename leaves `config.toml` as it was and removes the temporary file. The pattern already used by the avatar cache is the prior art.
- **Defaults per field**: `HubConfig` deserializes with the struct-level default, so every missing top-level field takes its value from `HubConfig::default()` (which keeps the non-trivial defaults such as the Personal quiet hours and the Jitsi base URL).
- **Configuration recovery** (`xbabel-store`): a new load entry returns the configuration together with an optional recovery outcome. A file that does not parse is renamed to `config.toml.broken-<unix seconds>`; then `config.toml.bak` is tried, then defaults. A read error other than «not found» (permissions) does not rename anything and starts from defaults. The existing repair steps (Personal calendar sources, unique source ids) run on whatever was loaded. The recovered configuration is not written back until the **Hub** saves.
- **StartNotice** (new glossary term): a notice the **Hub** shows once after start when it could not use its saved configuration or its cache as they were. It lives on `HubController`, the shell takes it and shows it in the existing shell status line (the line a **MeetingStage** fallback uses). Text comes from the copy catalog in both **InterfaceLanguage**s.
- **Cache fallback** (`xbabel-app` start): when `SqliteHubStore::open` fails, or when boot fails while reading the cache, the **Hub** boots on an in-memory store and records a **StartNotice**. `hub.sqlite` is not renamed, deleted or migrated further.
- **Single instance** (`xbabel-app` start): the interactive **Hub** takes an exclusive lock on a lock file in the data directory (standard library file locking, no new dependency). A second interactive **Hub** that cannot take the lock records an error **DiagnosticEvent**, prints one line to stderr and exits with status 1 before opening the cache. `--check` and `--mcp` do not take the lock.
- **Busy timeout** (`xbabel-store`): every SQLite connection the store opens on a file sets a five-second busy timeout.
- **Visible write failures** (`xbabel-app`): `HubController` gets one place that turns a failed cache or configuration write into an error **DiagnosticEvent** (subsystem, operation code, no foreign text) and a pending **Hub** line the shell shows in its status line. Every `let _ =` on a store write or on `persist_config` in controller and UI code goes through it; **Settings** writes keep their existing **Settings** status line for the visible part. Teardown paths where nothing can be shown keep the **DiagnosticEvent** only.
- **Guardrail**: `scripts/check-agent-guardrails.sh` rejects `let _ =` followed by a store write, `persist_config` or a `hub.set_…` call in `crates/xbabel-app/src`, with an allowlist file for reviewed exceptions.
- **Unsaved Transcript**: a **Transcript** whose save fails is kept in the in-memory list with id 0 and an «unsaved» flag; the **Hub** tick retries the save (at most once a minute) until it succeeds, then gives it its id. A failed transcription records an error **DiagnosticEvent**. The retention pass sets its last-pass time only after every delete succeeded; «Alle Transkripte löschen» returns its error to the **Settings** status line.
- **Today paint**: the view reads the clock once per paint and passes that time to the slot, the actions and the agenda. The action paint list no longer uses `expect`/`assert!`: a missing paint falls back to the neutral button paint and a surplus is ignored, each with a debug-level **DiagnosticEvent** in debug builds.
- **OAuth loopback** (`xbabel-calendar`): the wait loop answers any request that is not `GET /callback` with 404 and keeps waiting; a `/callback` with a wrong or missing `state` gets the failure page and the wait continues; a `/callback` with the expected `state` ends the wait with the code, or with the error Google sent (`error=access_denied`).

### Assumptions (owner to confirm; the audit names no owner decision for this wave)

- The broken configuration is moved aside, not deleted, and not repaired in place.
- A second **Hub** start exits instead of raising the first window (raising it needs a D-Bus activation path; out of scope).
- `--mcp` keeps writing to `hub.sqlite` directly; the busy timeout is the answer to overlaps rather than a read-only mode, because `create_draft` writes.

## Testing Decisions

- Tests check behaviour at the seam each ticket names: `xbabel-store` functions on a temp directory, `HubController` for **Hub**-visible behaviour, the `xbabel-calendar` loopback listener over a real local socket.
- A good test here sets up the failure for real (a read-only directory, a file that does not parse, a second open connection holding a write lock, a second lock holder, a socket that sends a preconnect) and asserts the visible outcome (file contents, the **StartNotice**, the shown line, the returned code), not internal calls.
- Prior art: `config_and_secrets` tests in `xbabel-store` for configuration load; controller tests under `crates/xbabel-app/src/controller/tests/` with an in-memory store; `ui_stage::poll_meeting_notice` tests for a notice reaching the shell status line; the loopback tests next to `wait_for_code`.
- Store failures are injected with a store double that fails a chosen write (the existing in-memory store wrapped), not by corrupting SQLite.

## Out of Scope

- Schema migrations with `user_version` and transactional rebuilds (audit D4, wave 6).
- Raising the running **Hub**'s window on a second start.
- Repairing a damaged `hub.sqlite`.
- Moving `persist_config` or other blocking work off the UI side (wave 2).
- File permissions of the data directory (wave 3).

## Further Notes

- Line numbers in the audit refer to `f5e97936`; tickets re-check them.
- `docs/FEATURES.md` gets the close entry when every ticket is done.
