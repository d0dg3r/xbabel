# 19: Hub: camera handover, tile widths, edit of a forward

**Status:** ready-for-agent

**Blocked by:** 10

**Touches:** crates/xbabel-app/src/computer_call_devices.rs, crates/xbabel-app/src/controller, crates/xbabel-app/src/ui_call_cockpit, crates/xbabel-teams

## What to build

Three parts of ticket 10 that need more than a line between engine and **Hub**.

- The **DeviceCheck** preview runs in a child process of its own. The engine can only take over a camera it opened itself, so the preview has to move to the engine first.
- The engine asks for each picture in the size it is told. A wrong width makes a **Call** look worse, so this needs a look at a real group **Call**.
- The engine sends the forwarded message again. The **Hub** still refuses the edit by its own check.

## Acceptance criteria

- [ ] The camera of the **DeviceCheck** preview is handed to the **Call** instead of being opened again
- [ ] The **Hub** tells the **Provider** how wide each person is drawn in the **Call Cockpit**, so small tiles get small pictures and the large one a sharp picture (`0810a07a`)
- [ ] A person whose tile is not drawn (collapsed strip) has a defined width, and a person who left is not named any more
- [ ] The comment of a forwarded message can be edited, and the forward stays as it was
