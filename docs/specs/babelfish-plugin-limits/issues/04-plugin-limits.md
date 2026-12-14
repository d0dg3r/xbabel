# 04: Plugins run with a minimal environment and limits

**What to build:** Plugin children get a cleared environment, 1 MiB reply lines, are killed on drop, and take their **Context** from config. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-plugin/src/lib.rs`

**Status:** done

- [x] `spawn_stdio_transport`: the child sees no `DBUS_SESSION_BUS_ADDRESS` and keeps `PATH`.
- [x] `StdioPluginTransport`: a reply line over 1 MiB fails.
- [x] `ChildStdioTransport`: dropping it ends the child.
- [x] `IpcChatProvider`: a **Conversation** takes the plugin **Account**'s **Context**, whatever the wire says.

## Comments

- 2026-12-14: RED: the child saw the session bus, a 1 MiB line went to the JSON decoder, a dropped transport left `sleep` running, and the wire's `personal` won. GREEN: `env_clear` plus `PATH`, `HOME`, `LANG`, `LC_ALL`, `XDG_RUNTIME_DIR`; a 1 MiB `take` on reads; kill and wait in `Drop`; `IpcChatProvider::new` takes the **Context**.
