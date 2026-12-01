# Feature Spec: Work Chats — Slack (`ChatProvider`)

**Status:** in-progress (Hub seams done; tickets `06`–`07` live Web API + OAuth)

## Problem Statement

Teams and Matrix already fill the Hub Chats rail, but Slack teams still live in the Slack app. The user cannot see Slack IMs and private channels beside other work chat under the same **Context** filter, Quiet Hours, or account badges, and cannot reply from the Hub without leaving xbabel.

## Solution

Add Slack as an in-tree **Provider** (`xbabel-slack`, ADR-0011) behind the existing `ChatProvider` contract. Settings add one or more Slack **Account**s (token paste now; OAuth loopback PKCE as polish; tokens in the OS keyring). Synced **Conversation**s (IMs, MPIMs, private channels) merge into the same cached Chats list. Open a **Conversation** for the latest page, mark-read, and send plain text. Spike F (`spikes/slack-chat`) proved the API mapping with dry-run, mock, and optional live token. Live `reqwest` Web API **Provider** wiring remains polish.

## User Stories

1. As a user, I want to add a Slack **Account** via OAuth loopback (or token paste), so that my Slack team sits beside Teams and Matrix.
2. As a user, I want several Slack **Account**s at once, so that Work and Personal Slack teams stay side by side.
3. As a user, I want user tokens and client secrets only in the OS keyring, so that `config.toml` never holds Slack secrets.
4. As a user, I want `team_id`, `team_name`, and `user_id` stored in config (non-secret), so that the Hub can label the **Account** after restart.
5. As a user, I want the Chats list to show Slack **Conversation**s mixed with Teams/Matrix, with an account badge, so that one inbox covers them.
6. As a user, I want the **Context** filter to hide Slack chats outside the selected **Context**.
7. As a user, I want the list to show title, unread count, and latest line from the local cache when the Hub opens.
8. As a user, I want only IMs, MPIMs, and private channels I already belong to — no public channel flood.
9. As a user, I want opening a Slack **Conversation** to show the latest page of messages when that **Session** is up.
10. As a user, I want the cached list to stay visible when Slack is down.
11. As a user, I want to send plain text in an open Slack **Conversation**.
12. As a user, I want a failed send to leave the cached list and show the error.
13. As a user, I want opening a **Conversation** to mark it read when the **Session** is up.
14. As a user, I want Quiet Hours to gate sound/desktop notify per **Context** while unread badges still update.
15. As a user, I want enabling/disabling a Slack **Account** like other sources.
16. As a user, I want sync/send errors without wiping other Hub state.
17. As a user, I want no Slack Calls/Huddles/Threads/files/reactions in this feature.
18. As a user, I want automated tests to use a fake provider / mock HTTP without a live Slack team.

## Implementation Decisions

- **ADR-0011:** New crate `xbabel-slack`; Hub attaches as another `ChatProvider`. Live `reqwest` + hand-rolled Web API is polish.
- **Auth:** Token paste Settings seam done; OAuth v2 user_scope + loopback PKCE deferred (ticket 05); secrets via `SecretStore` only.
- **List:** IM / MPIM / private channel → `ConversationKind::Direct` / `Group` via `map_slack_conversation_kind`; public channels dropped before Hub.
- **Cache / Hub:** Reuse existing Chats cache + `attach_chat_provider` / refresh path.
- **Updates:** Polling on Hub refresh; Socket Mode deferred.
- **Config:** `#[serde(default)]` fields.

## Testing Decisions

1. **Hub `ChatProvider` seam (primary):** `FakeSlackChatProvider` covers list merge, **Context** filter, history/send/mark-read, errors.
2. **Settings / secrets seam:** OAuth/paste stores tokens only in `SecretStore`; config holds team/user ids.
3. **Optional live / mock HTTP:** Env-gated; CI uses fakes. Spike F remains the compile/live probe.

## Out of Scope

- Public channels; channel directory/join; Slack Connect edge cases as a product surface.
- Socket Mode; Threads; files; reactions; Huddles; Calls; admin APIs.
- Agent-autonomous send; command-palette search over **Conversation**s.

## Further Notes

- Glossary: **Account**, **ChatProvider**, **Provider**, **Conversation**, **Hub**, **Session**, **Context**.
- Prior art: Matrix `work-chats-matrix`, Google PKCE loopback, Spike F.
- Tickets: `01`–`05` Hub seams **done**; live Web API **Provider** + OAuth PKCE polish follow-ups.
