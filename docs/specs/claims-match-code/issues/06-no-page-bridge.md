# 06: No Teams page bridge over a port

**What to build:** Delete `TeamsCdpEndpoint`; nothing builds it, and since cdp-pipe there is no port (C10). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-teams/src/chats.rs`

**Status:** done

- [x] `TeamsCdpEndpoint` and its three **Provider** impls are gone; the bridge parsers and their tests stay.

## Comments

Done. `TeamsCdpEndpoint` and its `ChatProvider`, `PresenceProvider` and `CallProvider` impls are deleted; the parsers and their tests stay. Nothing referenced it outside `chats.rs`.
