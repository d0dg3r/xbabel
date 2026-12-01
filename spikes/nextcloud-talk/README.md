# Spike G — Nextcloud Talk (Spreed OCS)

Throwaway probe. Not part of the Cargo workspace. Question: can Nextcloud Talk OCS (app-password Basic Auth) expose list / latest page / send / mark-read in a shape that maps to xbabel `ChatProvider`, with calls still routed to **MeetingStage**?

## Verdict

**Yes (API surface + offline mock).** `reqwest` + hand-rolled OCS JSON:

| Hub / `ChatProvider` | Spreed OCS |
| --- | --- |
| Session health | room list `200` / optional `cloud/user` |
| List | `GET /ocs/v2.php/apps/spreed/api/v4/room` — keep `type` 1 (DM) + 2 (group) |
| Latest page | `GET …/chat/{token}?lookIntoFuture=0` |
| Send plain text | `POST …/chat/{token}` `{ "message": "…" }` |
| Mark-read | `POST …/chat/{token}/read` |

Auth (grill): username + **app password** (Basic); `OCS-APIRequest: true`. Secrets only in keyring in product.

Filter: drop public (`type` 3) and changelog (`type` 4). Calls → Chromium **MeetingStage**, not native WebRTC.

Not proven without live env: pagination headers, lobby/412, federation rooms, rich-object message placeholders.

## How to re-run

```bash
cd spikes/nextcloud-talk
cargo run
NC_MOCK=1 cargo run
```

Live (never commit secrets):

```bash
export NC_URL='https://cloud.example.com'
export NC_USER='joe'
export NC_APP_PASSWORD='xxxx-xxxx-xxxx-xxxx'
# optional:
# export NC_SEND_TOKEN='roomtoken'
# export NC_SEND_TEXT='xbabel spike ping'
cargo run
```

## Capture

Validated decision → ADR-0012 + Feature Spec `work-chats-nextcloud-talk`. Code here stays throwaway.
