# Linux Global Shortcuts Go Through the Desktop Portal

The live **Hub** binds Mute, Answer, and Hangup when it starts, on Linux, through the XDG desktop portal GlobalShortcuts. The first bind may ask the compositor for permission once. A missing portal or a denied binding leaves the **Hub** and every **Call** running, and one rejected binding leaves the other two in place. The tray is a separate StatusNotifier item, not a shortcut.

## Considered Options

- **`hyprctl` keyword binds**: rejected. They are silent on Hyprland and absent on every other compositor. ADR-0002 is Linux first, not one compositor.
- **An X11 `XGrabKey` path**: rejected. The daily driver is Wayland. A grab that only works on X11 misses the session this **Hub** runs in.
- **Binding on the first Call**: rejected. A missing portal would stay invisible until a **Call** is already ringing.

## Consequences

- The portal is the only global-shortcut implementation in this program. Windows and macOS stay behind the existing **Hotkeys** trait and are not built here.
- Automated tests keep the recording double. They do not need a session bus.
- The **Hub** seam, the SIP audio path, and the StatusNotifier tray are specified in [`telephony-live`](../specs/telephony-live/spec.md). Tray and hotkey behaviour that does not need a live desktop stays in [`telephony-focus`](../specs/telephony-focus/spec.md).
