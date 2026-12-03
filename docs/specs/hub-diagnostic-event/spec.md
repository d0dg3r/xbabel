# Feature Spec: Hub DiagnosticEvent

**Status:** ready-for-agent

## Problem Statement

When something breaks in the **Hub**, nothing is left to read afterwards. The **Hub** process has no shared record of failures. A desktop launch has no terminal, so a line written only to stderr disappears. Teams library messages use a log facade that nothing in the **Hub** collects. A panic ends the process without a saved line. Putting tokens, message text, mail, or calendar text into a file would break the zero-token rule (ADR-0004).

## Solution

The **Hub** process records a **DiagnosticEvent**: one secret-free, human-readable line for the developer on this machine (ADR-0019). The line goes to a rotating file beside `hub.sqlite` and, when a terminal is attached, to stderr. The default level is `warn`. Every crate in the process uses one facade. The Teams library's existing log output joins that same stream. A panic is written, then the process still aborts. A **DiagnosticEvent** is not a **HubBackup** and not an **InterfaceLanguage** string.

## User Stories

1. As a developer, I want an unexpected failure in the **Hub** process recorded as a **DiagnosticEvent**, so that I can find the break after the run.
2. As a developer, I want one physical line per **DiagnosticEvent**, so that I can follow the file with `tail`.
3. As a developer, I want a newline inside a message folded into that same line, so that one event cannot split into two.
4. As a developer, I want the line to carry a UTC timestamp, a level, a subsystem, our message, and our error code, so that the break is named without another tool.
5. As a developer, I want the subsystem to be the crate name, so that a filter can name that crate alone.
6. As a developer, I want the default level to be `warn` when `RUST_LOG` is unset or empty, so that a normal run stays quiet.
7. As a developer, I want `info` and `debug` left out of the default file, so that notes do not hide breaks.
8. As a developer, I want `RUST_LOG=xbabel_teams=debug` to show `debug` for that subsystem only, for this run, so that I can investigate one crate without a rebuild.
9. As a developer, I want a global `RUST_LOG` level (`error`, `warn`, `info`, `debug`, `trace`) to apply to every subsystem, so that I can raise or quiet the whole process.
10. As a developer, I want `RUST_LOG` to be the only level control, so that `config.toml` and **Settings** stay free of a diagnostic switch.
11. As a developer, I want an expected input failure (empty passphrase, duplicate name) recorded at `info` at most, so that it stays out of the default file.
12. As a developer, I want an unexpected failure (provider abort, sync break, a file that should exist and does not) at `warn` or `error`, so that it appears in the default file.
13. As a developer, I want a panic recorded as a **DiagnosticEvent** even when the active filter would drop it, so that a panic is never silent.
14. As a developer, I want the process to abort after that panic line, so that a panic is saved and still a panic.
15. As a developer, I want a non-text panic payload recorded as code `panic` without those bytes, so that an opaque payload cannot leak into the file.
16. As a developer, I want the file named `diagnostics.log` in the same local data directory as `hub.sqlite`, so that I know where to look.
17. As a developer, I want that file created on first launch when the data directory is still missing, so that a new **Hub** has a record.
18. As a developer, I want the file to survive a restart, so that the tail of a crash is still there.
19. As a developer, I want at most five files of 1 MB each, so that a long run does not fill the disk.
20. As a developer, I want the oldest file to disappear when a newer one would make six, so that only the newest tail remains.
21. As a developer, I want the newest line in the current file after rotation, so that `tail` follows the live file.
22. As a developer, I want every file this record creates to be readable and writable only by my user, so that another account on the machine cannot read it.
23. As a developer, I want the same lines on stderr when a terminal is attached, so that a `cargo run` shows them as they happen.
24. As a developer, I want a desktop launch with no terminal to write the file only, so that stderr is not a second copy no one is reading.
25. As a developer, I want the **Hub** to start when the diagnostic file cannot be created, so that a full disk or a permissions problem does not block the **Hub**.
26. As a developer, I want that file failure reported once on stderr, so that the missed file is visible.
27. As a developer, I want later events of that run to go to stderr when the file is unavailable, so that the run still records somewhere.
28. As a developer, I want allowed metadata to be provider, **Account** id, error code, and target host, so that I can tell which **Account** failed.
29. As a developer, I want a target host rendered as host and port only, so that userinfo, password, path, and query never ride along in a URL.
30. As a developer, I want message text, mail, calendar text, tokens, cookies, and keyring material to have no field on a **DiagnosticEvent**, so that there is nowhere to put them.
31. As a developer, I want those contents absent from the line at every level, including `debug`, so that raising a subsystem does not open a secret.
32. As a developer, I want a foreign source (HTTP URL, browser text, library message) omitted from the line, so that the record does not depend on scrubbing.
33. As a developer, I want our message and our error code kept when that foreign source is dropped, so that the break is still named.
34. As a developer, I want no automatic enter and exit lines, so that the file stays a list of events.
35. As a developer, I want the Teams library's existing log lines in this same stream and at this same level, so that a Teams warning is not a second file.
36. As a developer, I want library `debug` (including WebRTC) absent at the default `warn`, so that the bridge does not flood the file.
37. As a developer, I want a Teams library `warn` to appear in the default file, so that a real library warning is visible.
38. As a developer, I want the facade installed before providers and the Teams library start, so that an early failure is included.
39. As a developer, I want the **Hub** check-command failure and the MCP-command failure recorded as **DiagnosticEvent**s, so that those paths use the same line as everything else.
40. As a developer, I want diagnostic lines kept out of the **InterfaceLanguage** catalog, so that they stay developer text in one language.
41. As a developer, I want no **Settings** surface for this record, so that it stays a developer sink.
42. As a developer, I want a test to read lines from a capture I install for that test, so that the suite does not write my real `diagnostics.log`.
43. As a developer, I want parallel tests to see only their own capture, so that one test cannot take another's lines.

## Implementation Decisions

- **ADR-0019** and the glossary term **DiagnosticEvent**. ADR-0004 still forbids **Session** secrets in plain files and logs. A **DiagnosticEvent** is not a **HubBackup**. Diagnostic text stays outside the **InterfaceLanguage** catalog.
- **One module in the shared core crate.** Every **Hub**-process crate already depends on that crate. Callers hand the module a **DiagnosticEvent**. The module formats the line and writes the output installed for this run. The **Hub** installs the rotating file and the stderr mirror at process start, before providers and before the Teams library. Tests install a capture instead. There is no second seam on the Hub controller, and a direct log call is not the contract.
- **The module does not resolve XDG paths and does not read `config.toml`.** The **Hub** passes the local data directory (the directory that contains `hub.sqlite`). The file name is `diagnostics.log`. The module creates that directory when it is missing. It does not change the permissions of the parent directory.
- **Line shape.** UTC time with millisecond resolution, level, subsystem, our message, then allowed fields `provider`, `account`, `code`, and `host`. One line. A newline in the message becomes a space. Unknown fields are dropped, not printed. `host` is host and optional port. The module has no field and no formatter for a message body, a mail, a calendar text, a token, a cookie, a keyring payload, or the Display of an arbitrary error. A helper that accepts one of our error types copies our message and our code and does not read a foreign source. There is no scrubber over the message text: a secret does not belong in our message.
- **Levels.** `error`, `warn`, `info`, `debug`, `trace`. Unset or empty `RUST_LOG` means `warn`. A bare level sets the floor for every subsystem. `target=level` raises or lowers that subsystem and leaves the others at `warn` unless a global level is present too. Expected input failures are emitted at `info`. Unexpected failures are emitted at `warn` or `error`.
- **Panic.** The installed hook writes one **DiagnosticEvent** for the panic and then continues the abort. That line is written even when the active filter would drop it. A text payload is the message. A non-text payload is code `panic` and carries no payload bytes. The subsystem is `panic`.
- **Sinks.** With a file in place and a terminal attached, each kept line goes to the file and to stderr. With a file in place and no terminal, the line goes to the file only. When the file cannot be created, install still succeeds, one notice goes to stderr, and later kept lines go to stderr for that run. Files the module creates are owner read/write only. Rotation keeps five files of 1 MB. The current file is the one a later read appends to. Two **Hub** processes may write the same file; this step does not take a lock.
- **Teams library.** Its existing log facade is attached to the same filter and the same line format. A `warn` from that library is a **DiagnosticEvent**. A `debug` from that library is absent at the default floor.
- **Startup commands.** The check-command failure and the MCP-command failure are **DiagnosticEvent**s at `error`. The MCP listening banner stays as it is.

## Testing Decisions

A good test drives the one module and reads the lines it produces. It does not render GPUI, does not launch Chromium, does not open the real data directory, and does not treat a file rotator or a filter parser as a second public seam.

Each test installs its own capture or its own temporary directory for the duration of that test. Parallel tests do not share a capture.

Cover at least: a line's timestamp, level, subsystem, message, and code; a folded newline; default `warn` hiding `info` and `debug`; `RUST_LOG=xbabel_teams=debug` showing `debug` for that subsystem and hiding `debug` for another; a global `RUST_LOG=error` hiding `warn`; an expected input failure emitted at `info`; an unexpected failure emitted at `warn` or `error`; a panic line present even under a filter that drops `error`, with the panic still propagating; a non-text panic recorded as code `panic` without payload bytes; `diagnostics.log` in the directory the caller passed; creation when that directory is missing; survival across a new install in the same directory; rotation leaving at most five files of 1 MB with the newest line in the current file; owner-only permissions on the created files; stderr mirroring when a terminal is attached and file-only when it is not; a failed create still installing, with one stderr notice and later lines on stderr; allowed fields present; a URL reduced to host and port; a foreign source omitted while our message and code remain; no body, mail, calendar, token, cookie, or keyring field on the line at `debug`; no enter/exit line for a call that only records one event; a Teams-library `warn` captured and a Teams-library `debug` absent at the default floor; check-command and MCP-command failures recorded as `error` events.

## Out of Scope

- A user-facing export, a JSON stream, or a cloud sink.
- A **Settings** control, a `config.toml` key, or an **InterfaceLanguage** string for this record.
- Span trees, or a line on entry and exit of every function.
- A scrubber that tries to redact secrets inside our message text.
- Chromium **MeetingStage** console output, the windowless browser **Session**'s page logs, and logs from an out-of-process IPC plugin.
- A sweep that adds a **DiagnosticEvent** at every existing failure site in every provider.
- A lock or a merge rule for two **Hub** processes writing one file.
- Changing what a **HubBackup** contains, or writing this record into `hub.sqlite`.

## Further Notes

Tickets come next, in a follow-up to this spec. The buildable core is the facade, the sinks, the filter, the panic hook, the Teams log bridge, and the two startup-command failures. Provider call sites start using the facade as those providers are touched; this spec does not make that sweep part of done.
