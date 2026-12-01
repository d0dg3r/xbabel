# Feature Spec: Work Chats — Matrix (`ChatProvider`)

**Status:** done (incl. ticket `06` live `matrix-sdk`)

## Problem Statement

Teams chat already fills the Hub Chats rail, but self-hosted and FOSS work chat (Matrix) still lives in Element or another client. The user cannot see Matrix DMs and private rooms beside Teams under the same **Context** filter, Quiet Hours, or account badges, and cannot reply from the Hub without leaving xbabel.

## Solution

Add Matrix as an in-tree **Provider** (`xbabel-matrix` on `matrix-sdk`, ADR-0009) behind the existing `ChatProvider` contract. Settings add one or more Matrix **Account**s (homeserver, MXID, device id; access token in the OS keyring). Synced **Conversation**s (DMs + non-public joined rooms) merge into the same cached Chats list as Teams. Open a thread for the latest page, mark-read, and send plain text. Encrypted rooms decrypt best-effort; otherwise show a clear Element fallback. Spike E (`spikes/matrix-chat`) proved the API mapping.

## User Stories

1. As a user, I want to add a Matrix **Account** in Settings (homeserver URL, MXID, device id, access token, **Context**), so that my homeserver sits beside Teams and calendars.
2. As a user, I want several Matrix **Account**s of the same kind at once, so that Work and Personal homeservers stay side by side.
3. As a user, I want the access token only in the OS keyring, so that `config.toml` never holds Matrix secrets.
4. As a user, I want MXID and device id stored in config (non-secret), so that `restore_session` can rebuild the **Session** after restart.
5. As a user, I want the Chats list to show Matrix **Conversation**s mixed with Teams, with an account badge, so that one inbox covers both.
6. As a user, I want the **Context** filter (All, Work, Personal) to hide Matrix chats outside the selected **Context**, so that the inbox matches calendar and Teams.
7. As a user, I want the list to show title, unread count, and latest line from the local cache when the Hub opens, so that I see Matrix chats offline.
8. As a user, I want only DMs and non-public joined group rooms in the list, so that public lobby rooms do not flood the inbox.
9. As a user, I want Spaces to appear only as flat rooms when I am joined, with no Spaces hierarchy UI, so that v1 stays simple.
10. As a user, I want opening a Matrix **Conversation** to show the latest page of messages when that **Session** is up, so that I can read in the Hub.
11. As a user, I want the cached list to stay visible when the Matrix **Session** is down, so that an offline Hub does not look empty.
12. As a user, I want to send plain text in an open Matrix **Conversation**, so that I can reply without Element.
13. As a user, I want a failed send to leave the cached list in place and show the error, so that a down homeserver does not wipe the inbox.
14. As a user, I want opening a **Conversation** to mark it read when the **Session** is up, so that the unread badge clears.
15. As a user, I want a new message to raise the unread count even during Quiet Hours, so that I still see what arrived.
16. As a user, I want message sound and desktop notification to follow that **Context**'s Quiet Hours, so that after-hours Work Matrix stays quiet while the badge remains.
17. As a user, I want encrypted rooms to decrypt when the SDK can, so that E2EE chats work without a second client when possible.
18. As a user, I want undecryptable encrypted rooms to stay listed with a clear «in Element öffnen» fallback, so that I am not blocked or lied to.
19. As a user, I want enabling/disabling a Matrix **Account** like other sources, so that I control what syncs.
20. As a user, I want sync and send errors surfaced without wiping other Hub state, so that a bad homeserver does not break Teams or calendar.
21. As a user, I want no Matrix voice/video Call in this feature, so that media stays on **MeetingStage** / SIP / Teams Org **Call**.
22. As a user, I want Slack and the IPC plugin host deferred, so that Matrix ships first on the shared `ChatProvider` seam.
23. As a user, I want the command palette to keep searching **UnifiedEvent**s only, so that chat search stays a later change.
24. As a user, I want bots that appear as DMs to remain in the list when Matrix presents them as direct, so that the Hub matches Element's DM list shape where possible.

## Implementation Decisions

- **ADR-0009:** New crate `xbabel-matrix` wraps `matrix-sdk` (`e2e-encryption`); Hub attaches it as another `ChatProvider` beside Teams.
- **Auth:** Homeserver URL + `user_id` + `device_id` in config; access token via `SecretStore` only. Restore via `MatrixSession` / `restore_session` (Spike E).
- **Rooms:** Filter `joined_rooms` to `is_direct` OR non-public join; map to `ConversationKind::Direct` / `Group` (Bot when applicable).
- **Cache:** Reuse existing SQLite **Conversation** summary cache; message bodies not required offline beyond latest line.
- **Hub:** Existing Chats UI + `attach_chat_provider` / refresh path; Matrix rows carry Matrix **Account** badge and **Context**.
- **E2EE:** Best-effort decrypt; undecryptable → fallback copy, no silent drop.
- **Config:** Backwards-compatible `#[serde(default)]` fields.
- **Out of this feature:** Sliding Sync as optimization only if needed; IPC plugin host; Slack; Matrix VoIP.

## Testing Decisions

Tests hit public behaviour through fakes. They do not need a live homeserver, write access tokens to disk, or assert Element UI.

1. **Hub `ChatProvider` seam (primary):** Fake Matrix provider covers list merge with Teams, **Context** filter, session-required history/send, mark-read, Quiet Hours notify gating, and E2EE fallback signalling on a conversation.
2. **Settings / secrets seam:** Adding a Matrix **Account** stores token only in `SecretStore`; config holds homeserver + MXID + device id.
3. **`xbabel-matrix` adapter seam (optional live):** Env-gated or fake HTTP; CI uses fakes. Spike E remains the compile/live probe.

Prior art: Teams chat Hub fakes, IMAP/CardDAV keyring Settings tests, Spike E `spikes/matrix-chat`.

## Out of Scope

- Slack; Nextcloud Talk chat-depth beyond **MeetingStage**; IPC/JSON-RPC plugin host (follow-up).
- Matrix voice/video (Element Call), reactions, edits, threads, file uploads, stickers.
- Spaces navigation UI; public room directory / join from Hub.
- Password/OIDC login flows (token paste v1); cross-signing UX productization.
- Command-palette search over **Conversation**s; agent-autonomous send.

## Further Notes

- Glossary: **Account**, **ChatProvider**, **Context**, **Conversation**, **Provider**, **Session**, **Hub**.
- Spike pointer: `spikes/matrix-chat` (verdict yes).
- Tickets: `01` account + keyring → `02` list into unified inbox → `03` thread + mark-read → `04` send → `05` Settings UI + live restore polish (E2EE fallback can land with `03`).
