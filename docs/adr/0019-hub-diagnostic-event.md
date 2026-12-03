# Local DiagnosticEvent For The Hub Process

A **DiagnosticEvent** is a structured, secret-free developer record from the **Hub** process, written so a failure on this machine can be read after the fact. The **Hub** records one human-readable line per event to a rotating file beside `hub.sqlite` and, when a terminal is attached, to stderr. The default level is `warn`. A **Session** secret, a message, a mail, or a calendar text never appears in a line, including at `debug` ([ADR-0004](0004-multi-account-contexts-and-auth.md)). A **DiagnosticEvent** is not a **HubBackup**.

## Considered Options

- **Stderr only**: rejected. A **Hub** started without a terminal would keep nothing.
- **User export, JSON, or a cloud sink now**: rejected. Those are a later product, with their own redaction, for a different reader.
- **Span trees, or a line per function**: rejected. One event per observable failure or lifecycle point is enough to find a break.
- **Keep foreign error text and scrub it**: rejected. A URL, a browser string, or a library message can carry a secret or a content body, and scrubbing misses the next shape. The line keeps our message and our error code.
- **A level in `config.toml` or in Settings**: rejected. The level is an environment switch for this run (`RUST_LOG`). Expected input failures stay at `info` and are absent at the default `warn`.
- **Refuse to open the Hub when the file cannot be created**: rejected. The **Hub** still starts and reports that once on stderr.

## Consequences

- Every crate in the **Hub** process emits through one facade. The Teams library's existing `log` output joins that same stream and the same level, so WebRTC stays quiet at `warn`.
- The file survives restarts, is readable only by the user, and rotates as five files of 1 MB. Two **Hub** processes at once can interleave lines in that file.
- A panic is recorded, then the process still aborts.
- Chromium **MeetingStage**, the windowless browser **Session**, and out-of-process IPC plugins are not sources yet.
- Diagnostic lines are not **InterfaceLanguage** catalog strings.
