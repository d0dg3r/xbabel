# Feature Spec: Local Attack Surface, Second Part

**Status:** done

Wave 3 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md): the rest of B4 (Talk and Matrix), B9 and B12. The first part is [local-attack-surface](../local-attack-surface/spec.md).

## Problem Statement

Three smaller leaks were left after the first part:

- **Talk and Matrix** send an app password or access token over plain `http://` to any host. CalDAV and CardDAV already refuse that.
- **Diagnostics**: raw **Provider** and browser texts go to the log with full URLs. A Graph `$filter` names the person searched for, and an e-mail address may sit in an error. The `log` bridge passes records of every dependency, so HTTP and TLS crates can log URLs and headers.
- **Key store**: Teams Chromium does not pin `--password-store`. A windowless start may fall back to `basic`, which keeps the MSAL cookie almost in the clear.

## Solution

- Talk and Matrix credentials follow the same rule as WebDAV: https, or plain http to this machine.
- A diagnostic message keeps the scheme, host and port of a URL and drops its path and query. E-mail addresses become `<email>`. The `log` bridge passes only the **Hub**'s crates, the Teams Engine's and its WebRTC stack.
- Teams Chromium starts with one pinned `--password-store`, with or without a window.

## Tickets

- [01: Talk and Matrix credentials only over https or to this machine](issues/01-talk-matrix-https.md) (`done`)
- [02: Diagnostics keep the host, not the path, query or e-mail](issues/02-diagnostics-redaction.md) (`done`)
- [03: Teams Chromium pins its key store](issues/03-password-store.md) (`done`)

## User Stories

1. As a **Hub** user, I want my Talk app password and Matrix token never to cross the network in the clear.
2. As a **Hub** user sharing a diagnostics file, I want it not to name the people I searched for or hold full request URLs.
3. As a **Hub** user, I want my Teams cookies under the desktop key store, also for a **Session** without a window.

## Implementation Decisions

- **Talk** (`TalkHttpChatProvider::credentialed_url`) and **Matrix** (`prepare_restore_session`) check `web_credentials::may_carry_credentials` before any request, with the shared `PLAIN_HTTP_REFUSED` text. reqwest already drops `Authorization` on a redirect to another host.
- **Redaction** (`xbabel-core` `diagnostics::redact_text`) runs in `format_line` for every **DiagnosticEvent**, and on the status-error line the Hub controller writes. A URL becomes `scheme://host[:port]/…`; `user@example.com` becomes `<email>`. The message is not cut, because the log rotation keeps long lines whole on purpose.
- **Log bridge** (`log_target_kept`): `enabled` and `log` accept only targets whose crate is `xbabel*`, `session`, `chatsvc`, `calling` or `libwebrtc`.
- **Key store** (`xbabel-core` `chromium_password_store`): `kwallet5` or `kwallet6` on KDE (from `KDE_SESSION_VERSION`), `gnome-libsecret` everywhere else. These are the stores a Chromium window picks itself on these desktops, so existing profiles keep their key. `teams_chromium_command` adds it for both launch modes. The **MeetingStage** holds no Teams login and stays unpinned.

## Testing Decisions

- Talk: a provider on `http://cloud.example.org` refuses before any request. Matrix: an http homeserver on another host is refused, while loopback is accepted.
- Redaction: table tests on `redact_text`, plus a captured line through `record`, and the app's status-error line.
- Log bridge: kept and dropped targets.
- Key store: the chooser per desktop, and the Teams command with and without a window carries the same flag.

## Out of Scope

- A profile whose cookies were once written under `basic` (a desktop without a key store at the time) asks for the Teams sign-in once.
- Cutting long messages: the file sink already rotates at 1 MB.
