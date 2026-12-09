# 04: Slack sorts the Chats list without HTTP

**What to build:** The Slack **Provider** keeps an activity time per **Conversation** from data it already fetched: the list row's update time when it has one, otherwise the newest message the **Hub** already read. `latest_message_epoch_secs` reads only that and never reaches the network.

**Blocked by:** none

**Touches:** `crates/xbabel-slack/src/lib.rs`

**Status:** ready-for-agent

- [ ] **Provider** (Slack): sorting a listed Slack **Account** against a fixture server sends no `conversations.history` request.
- [ ] **Provider** (Slack): a **Conversation** whose list row carries an update time returns that time.
- [ ] **Provider** (Slack): a **Conversation** with no known time returns none and stays listed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
