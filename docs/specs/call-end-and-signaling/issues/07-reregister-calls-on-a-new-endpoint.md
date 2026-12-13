# 07: Re-register running Calls on a new endpoint

**What to build:** When the Teams realtime endpoint changes (`RealtimeEvent::Endpoint` with a new `trouter_uri`), running **Call**s get callback links on the new endpoint, and the change is written to the timeline trace (audit A9b). See [spec](../spec.md).

**Blocked by:** None, but needs the owner: the hypothesis comes from the live test on 2026-12-11 and must be reproduced live first (`debug/c4s1-probes.patch`).

**Touches:** `vendor/teams-engine/crates/calling/src/engine.rs`

**Status:** ready-for-human

- [ ] Owner: reproduce the stop (web client joins and leaves, then the **Hub** gets no signaling) with the probes and record whether the endpoint changed.
- [ ] Teams Engine: on an endpoint change, a running **Call** re-registers its callback links (or re-subscribes), checked by an engine test with a changed `trouter_uri`.
- [ ] Teams Engine: the endpoint change appears in the timeline trace.
