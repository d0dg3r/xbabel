# 06: Live Slack Web API `ChatProvider`

**What to build:** `reqwest`-backed Slack **Provider** (Spike F methods) that Hub can attach after `add_slack_account` using the keyring token. CI stays on fakes + mock HTTP.

**Blocked by:** 01–05 Hub seams done

**Status:** done

## Seams

1. **HTTP client** — injectable base URL for mock servers in tests.
2. **ChatProvider** — `auth.test`, list (im/mpim/private → Direct/Group), history, send, mark-read.
3. **Hub attach** — after paste/add, attach live provider when not in pure unit-test injection path.

## Acceptance

- [x] Live provider maps Spike F JSON onto `ChatProvider` (mock HTTP in CI).
- [x] Hub `add_slack_account` attaches the live provider (tests may still inject Fake).
- [x] Public channels still dropped; private → `Group`.
