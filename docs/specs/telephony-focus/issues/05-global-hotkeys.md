# 05: Global Hotkeys

**What to build:** Configurable global hotkeys for Mute, Answer, and Hangup that work while another app is focused. Defaults avoid `Ctrl+K`. Platform trait + recording double in tests.

**Blocked by:** 02 — Inbound/Outbound Softphone Call

**Status:** done

- [x] Global Mute / Answer / Hangup dispatch into Hub `CallProvider` controls.
- [x] Bindings are configurable; defaults do not conflict with the command palette (`Ctrl+K`).
- [x] Quiet Hours still apply to alert-like behaviour; hotkeys that act on an already-ringing/active call remain available.
- [x] CI uses a recording hotkey double; no real global grab in automated tests.
