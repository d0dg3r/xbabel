# Rust + GPUI Greenfield with Linux-First Delivery

xbabel is built as a fresh Rust workspace using GPUI for GPU-accelerated rendering, rather than forking `rusty-teams` or adopting a web-frontend shell like Tauri. Delivery targets Linux (Wayland + X11) first, with platform traits and CI designed from day one for Windows and macOS.

## Considered Options

- **Fork `rusty-teams`**: rejected to avoid refactoring Teams-specific tenant/restart assumptions across every crate while learning from its proven patterns (`session`, `chatsvc`, `calling`, `store`, `mcp`).
- **Tauri v2 (Rust core + Web UI)**: rejected to keep native GPUI speed, crisp keyboard ergonomics, and direct crate synergy with `rusty-teams`.

## Consequences

Platform-specific surfaces (Wayland ScreenCast portal, Chromium MeetingStage hosting, OS keyring, tray) must live behind clean trait boundaries in dedicated crates so Windows and macOS implementations drop in without rewriting core logic.
