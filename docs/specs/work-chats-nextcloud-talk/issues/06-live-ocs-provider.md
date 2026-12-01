# 06: Live Spreed OCS `ChatProvider`

**What to build:** `reqwest`-backed Talk **Provider** (Spike G methods) that Hub attaches after `add_talk_account`. CI uses mock HTTP / fake backend.

**Blocked by:** 01–05 Hub seams

**Status:** ready-for-agent

## Seams

1. **HTTP client** — injectable base URL for mock OCS servers in tests.
2. **ChatProvider** — room list (type 1+2), history, send, mark-read, health.
3. **Hub attach** — live provider on add (tests may inject Fake).

## Acceptance

- [ ] Live provider maps Spike G OCS JSON onto `ChatProvider` (mock HTTP in CI).
- [ ] Hub `add_talk_account` attaches the live provider (`has_chat_provider`).
- [ ] Public/changelog rooms still dropped.
