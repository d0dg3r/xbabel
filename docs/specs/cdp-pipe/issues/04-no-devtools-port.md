# 04: No DevTools port in production code

**What to build:** The TCP DevTools code (`pick_free_port`, `/json/list` over HTTP, the WebSocket client) leaves production code, and a guardrail keeps `--remote-debugging-port` out of `crates/*/src`. See [spec](../spec.md).

**Blocked by:** 02, 03

**Touches:** `crates/xbabel-core/src/cdp.rs`, `scripts/check-agent-guardrails.sh`

**Status:** done

- [x] Guardrail «no DevTools port in production code» fails on `--remote-debugging-port` or `pick_free_port` under `crates/*/src`.
- [x] `xbabel-core`: `pick_free_port` and the HTTP `/json/list` reader are gone.

## Comments

- 2026-12-14: Guardrail RED on `pick_free_port` in `xbabel-core`, GREEN after its removal (the HTTP/WebSocket reader left with 01). The 13 catalog entries for the old port, HTTP and WebSocket messages had no producer left and are gone; the pipe messages got English copy (RED test first).
