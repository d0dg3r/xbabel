# Spike F — Slack chat (Web API)

Throwaway probe. Not part of the Cargo workspace. Question: can Slack OAuth v2 + Web API expose list / latest page / send in a shape that maps to xbabel `ChatProvider` without Socket Mode or a heavy SDK?

## Verdict

**Yes (API surface + offline mock).** `reqwest` + hand-rolled JSON:

| Hub / `ChatProvider` | Slack Web API |
| --- | --- |
| Session health | `auth.test` → team_id / user_id |
| List | `conversations.list?types=im,mpim,private_channel` + drop non-private |
| Latest page | `conversations.history` |
| Send plain text | `chat.postMessage` |
| Mark-read | `conversations.mark` |

Auth (grill): Loopback OAuth v2 with **user_scope**; `client_id` may ship in binary; **client_secret + user token (+ refresh if issued) only in SecretStore**. Token-paste remains a Settings fallback. Spike finding: `oauth.v2.access` still wants `client_secret` even when `code_verifier` (PKCE) is sent.

Updates v1: Hub polling on refresh — Socket Mode deferred.

Not proven without live token: real workspace pagination cursors, IM display names via `users.info`, refresh-token lifetime.

## How to re-run

```bash
cd spikes/slack-chat
cargo run
SLACK_MOCK=1 cargo run
```

Live (token never committed):

```bash
export SLACK_USER_TOKEN='xoxp-…'
# optional:
# export SLACK_SEND_CHANNEL='D…'
# export SLACK_SEND_TEXT='xbabel spike ping'
# export SLACK_CLIENT_ID='…'
cargo run
```

## Capture

Validated decision → ADR-0011 + Feature Spec `work-chats-slack`. Code here stays throwaway.
