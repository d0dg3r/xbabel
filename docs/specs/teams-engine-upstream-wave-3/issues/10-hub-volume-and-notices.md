# 10: Hub: call volume and the new notices

**Status:** ready-for-agent

**Blocked by:** 06

**Touches:** crates/xbabel-app/src/controller, crates/xbabel-app/src/ui_*.rs, crates/xbabel-app/src/main.rs, crates/xbabel-teams

## What to build

The engine already has the volume of a **Call** and the notice «speaking while muted»; the **Hub** shows neither. The upstream look is only a model, our **Call Cockpit** stays.

## Commits

- `d4a305e2` feat(calls): set the volume of a call and mute the speaker (#1743)
- `3bb7c424` feat(calls): the call volume looks and behaves as in Teams (#1747)
- `aa2a50f8` feat(calls): say when you speak while your microphone is muted

## Acceptance criteria

- [ ] A message with a file or a card can be edited: the engine sends both again, so `holds_unwritable` no longer has to refuse them
- [ ] The own status of a personal **Account** can be set
- [ ] `HubController` sets the **Call** volume through the **Provider**; 0 mutes the speaker
- [ ] A volume control in the **Call Cockpit**: `ui_*.rs` and `main.rs` call that controller method
- [ ] `HubController` shows «speaking while muted», who muted you, and who started a recording, in both **InterfaceLanguage**s
- [ ] The camera of the **DeviceCheck** preview is handed to the **Call** instead of being opened again
- [ ] The **Hub** knows who shows a whiteboard or a presented file; a share asks before it ends that too, as it does for a screen (ticket 02)
- [ ] The **Hub** tells the **Provider** how wide each person is drawn in the **Call Cockpit**, so small tiles get small pictures and the large one a sharp picture (`0810a07a`)
- [ ] The **Call** health shows size, frame rate and bit rate of our own video (`e2ef8a9d`)
