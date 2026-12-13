# 04: No DevTools port in production code

**What to build:** The TCP DevTools code (`pick_free_port`, `/json/list` over HTTP, the WebSocket client) leaves production code, and a guardrail keeps `--remote-debugging-port` out of `crates/*/src`. See [spec](../spec.md).

**Blocked by:** 02, 03

**Touches:** `crates/xbabel-core/src/cdp.rs`, `scripts/check-agent-guardrails.sh`

**Status:** ready-for-agent

- [ ] Guardrail «no DevTools port in production code» fails on `--remote-debugging-port` or `pick_free_port` under `crates/*/src`.
- [ ] `xbabel-core`: `pick_free_port` and the HTTP `/json/list` reader are gone.

## Comments
