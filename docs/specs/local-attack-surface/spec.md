# Feature Spec: Local Attack Surface

**Status:** ready-for-agent

Wave 3 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md), first part: the small findings B3, B4, B6, B10 and B13. The large findings (B1 Chromium debugging over a pipe, B2 **MeetingStage** partitions) and the import, MCP and plugin findings (B5, B7, B8, B9, B11, B12, B14) stay in the audit for later specs.

## Problem Statement

Another local user, a malicious server or a crafted link can reach what the **Hub** keeps private:

1. `hub.sqlite`, `config.toml`, the **HubBackup** files and their folders are created with the default umask (0644/0755). Other users on the machine can read previews, transcripts and contacts (audit B3). Only `diagnostics.log` is 0600.
2. CalDAV follows every redirect and every `href` from the server with Basic auth, even to another host or from https to http. CardDAV sends Basic auth over plain http (audit B4).
3. News links go to `xdg-open` unchecked: `file://`, `smb://` or any custom handler opens (audit B6).
4. `#[derive(Debug)]` on structs that hold passwords and tokens (IMAP, CardDAV, Matrix, Slack, Google) prints the secret in any debug or panic output (audit B10).
5. The avatar cache falls back to the predictable shared `/tmp/xbabel-avatars`, and remote avatar URLs are fetched over http too (audit B13).

## Solution

- The **Hub**'s data and config folders are 0700 and the files in them 0600, on every open and save. Existing installs are tightened on the next start.
- WebDAV credentials stay on their origin: CalDAV and CardDAV send Basic auth only over https, or plain http to a loopback host. A redirect or `href` that leaves the origin is refused.
- `XdgUrlOpener` opens only `http` and `https` URLs.
- Secret-bearing structs get a hand-written `Debug` that leaves the secret out.
- The avatar fallback lives in `$XDG_RUNTIME_DIR`, and a remote avatar is fetched only over https.

## Tickets

- [01: Only web links open](issues/01-only-web-links-open.md) (`ready-for-agent`)
- [02: Private data files](issues/02-private-data-files.md) (`ready-for-agent`)
- [03: WebDAV credentials stay on their origin](issues/03-webdav-credentials-stay-on-their-origin.md) (`ready-for-agent`)
- [04: Secrets stay out of debug output](issues/04-secrets-stay-out-of-debug-output.md) (`ready-for-agent`)
- [05: Avatars stay private](issues/05-avatars-stay-private.md) (`ready-for-agent`)

## User Stories

1. As a **Hub** user on a shared machine, I want my message previews, transcripts and contacts unreadable for other users.
2. As a **Hub** user, I want my calendar password never sent to a host I did not configure, or over plain http.
3. As a **Hub** user, I want a news link to open only a web page, never a local file or another program.
4. As a **Hub** user, I want my passwords and tokens never to show up in logs or crash output.
5. As a **Hub** user, I want cached avatars kept where only I can read them.

## Implementation Decisions

- **File modes** (`xbabel-store`): one small module with `private_dir_all` (create with 0700, tighten an existing folder) and `write_private` (create with 0600). `SqliteHubStore::open` tightens the folder and the database file; SQLite gives its `-wal`/`-shm` files the database file's mode. `save_config` writes the temporary file 0600, and `.bak` is tightened too. The **HubBackup** export writes its file 0600 and leaves the folder it is written to alone (the user may have chosen it). Unix only; elsewhere the helpers create as before. No process-wide `umask`: the explicit modes on the data folder already cover the Chromium profiles inside it, and a umask would also change files the **Hub** hands to other programs.
- **WebDAV** (`xbabel-calendar`, `xbabel-mail`): a URL may carry Basic auth if it is https, or http to `localhost`/`127.0.0.0/8`/`::1`. CalDAV checks every request URL and refuses a redirect or `href` whose origin (scheme, host, port) differs from the URL it came from. The error messages stay fixed and carry no server text.
- **Links** (`xbabel-core`): `XdgUrlOpener::open_url` refuses any scheme other than `http`/`https` before it spawns anything. `RecordingUrlOpener` stays a plain recorder for tests.
- **Debug** (`xbabel-mail`, `xbabel-matrix`, `xbabel-slack`, `xbabel-calendar`): hand-written `Debug` in the style of `calling::relay::RelayCredentials`: non-secret fields shown, then `finish_non_exhaustive()`.
- **Avatars** (`xbabel-app`, `xbabel-mail`): the fallback directory is `$XDG_RUNTIME_DIR/xbabel-avatars`. Without `XDG_RUNTIME_DIR`, the **Hub** keeps no avatar cache on disk for that run. `fetch_remote_photo_bytes` refuses a non-https URL before any request.

## Testing Decisions

- File modes: store tests on a temporary folder read the modes back after open and save; one test starts from a 0644 file and sees it tightened.
- WebDAV: unit tests on the origin and credential checks, and the existing loopback test servers keep working because loopback http stays allowed.
- Links: `XdgUrlOpener` with a `file://` URL returns an error; no `http` URL is opened in tests.
- Debug: per struct, `format!("{:?}")` does not contain the secret.
- Avatars: the fallback choice as a pure function; `fetch_remote_photo_bytes("http://…")` errors without network.

## Out of Scope

- B1 Chromium debugging over a pipe and B2 **MeetingStage** partitions: each needs its own spec, and B1 likely a spike.
- B5 **HubBackup** import hardening, B7/B8/B14 MCP and local LLM, B9 diagnostics text, B11 plugin sandbox, B12 `--password-store` (needs verifying on a desktop).
- Talk and Matrix credentials over http (same rule as WebDAV, different clients): a follow-up ticket once this rule has landed.
