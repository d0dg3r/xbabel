# Spike E — Matrix chat (`matrix-sdk`)

Throwaway probe. Not part of the Cargo workspace. Question: can `matrix-sdk` restore an access-token session and expose list / latest page / send in a shape that maps to xbabel `ChatProvider` without a second chat stack?

## Verdict

**Yes (API surface + dry-run compile).** `matrix-sdk` `0.20` with `e2e-encryption`:

| Hub / `ChatProvider` | `matrix-sdk` |
| --- | --- |
| Session restore | `Client::builder` → `restore_session(MatrixSession)` |
| List | `joined_rooms` + `Room::is_direct` / join-rule filter |
| Latest page | `Room::messages(MessagesOptions::backward())` |
| Send plain text | `Room::send(RoomMessageEventContent::text_plain(..))` |
| Mark-read | read receipt / timeline mark (ticket detail) |

Auth finding vs grill «homeserver + token only»: **`restore_session` also needs `user_id` + `device_id`**. Put those in `config.toml` (non-secret); access token (and optional refresh) only in `SecretStore`.

E2EE: enable crate feature; decrypt best-effort. If a room stays undecryptable, Hub shows the Element fallback copy (grill Q8).

Room policy: keep DMs + non-public joined rooms; skip publicish lobbies.

Not proven without live env (optional): real homeserver sync latency, crypto store path under XDG, sliding sync.

## How to re-run

```bash
cd spikes/matrix-chat
cargo run
```

Live (token never committed):

```bash
export MATRIX_HOMESERVER=https://matrix.example.com
export MATRIX_USER_ID='@joe:example.com'
export MATRIX_DEVICE_ID=XBABELSPIKE
export MATRIX_ACCESS_TOKEN='syt_…'
# optional:
# export MATRIX_SEND_ROOM='!room:example.com'
# export MATRIX_SEND_TEXT='xbabel spike ping'
cargo run
```

## Capture

Validated decision → ADR-0009 + Feature Spec `work-chats-matrix`. Code here stays throwaway.
