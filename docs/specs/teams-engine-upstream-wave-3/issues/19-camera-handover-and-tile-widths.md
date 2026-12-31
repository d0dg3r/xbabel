# 19: Hub: camera handover, tile widths, edit of a forward

**Status:** done

**Blocked by:** 10

**Touches:** crates/xbabel-app/src/computer_call_devices.rs, crates/xbabel-app/src/controller, crates/xbabel-app/src/ui_call_cockpit, crates/xbabel-teams

## What to build

Three parts of ticket 10 that need more than a line between engine and **Hub**.

- The **DeviceCheck** preview runs in a child process of its own. The engine can only take over a camera it opened itself, so the preview has to move to the engine first.
- The engine asks for each picture in the size it is told. A wrong width makes a **Call** look worse, so this needs a look at a real group **Call**.
- The engine sends the forwarded message again. The **Hub** still refuses the edit by its own check.

## Acceptance criteria

- [x] The camera of the **DeviceCheck** preview is handed to the **Call** instead of being opened again
- [x] The **Hub** tells the **Provider** how wide each person is drawn in the **Call Cockpit**, so small tiles get small pictures and the large one a sharp picture (`0810a07a`)
- [x] A person whose tile is not drawn (collapsed strip) has a defined width, and a person who left is not named any more
- [x] The comment of a forwarded message can be edited, and the forward stays as it was

## Notes

- The **DeviceCheck** opens its camera with the engine. A **Call** with video that is dialled or answered during the check goes on with it. Without video, or without the engine (page **Call**, SIP), the camera goes off as before.
- While an incoming **Call** rings, only the sound of the check stops. The camera waits for the answer and goes off when the ring ends or the user leaves the page.
- The engine knows cameras by their `/dev/video` number, the **Hub** saves the PipeWire name. Before this ticket a **Call** took the default camera whatever was saved. Now the computer translates the name (`call_camera`).
- Two changes to the engine, both named in the ledger: `accept_ring_with_camera`, and a video answer takes over an open camera. Upstream does this for a prepared join only.
- A tile reports the width of the picture that covers it, in device pixels, in steps of 16. The width is sent once a second at most and only when it changed. A person without a drawn tile gets 176.
- A forward without the service's own mark (`originalMessageContext`), or with more than words in its comment, still refuses the edit.
- Not checked live: ticket 16.
