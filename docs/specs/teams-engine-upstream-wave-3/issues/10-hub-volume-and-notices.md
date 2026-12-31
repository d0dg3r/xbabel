# 10: Hub: call volume and the new notices

**Status:** done

**Blocked by:** 06

**Touches:** crates/xbabel-app/src/controller, crates/xbabel-app/src/ui_*.rs, crates/xbabel-app/src/main.rs, crates/xbabel-teams

## What to build

The engine already has the volume of a **Call** and the notice «speaking while muted»; the **Hub** shows neither. The upstream look is only a model, our **Call Cockpit** stays.

## Commits

- `d4a305e2` feat(calls): set the volume of a call and mute the speaker (#1743)
- `3bb7c424` feat(calls): the call volume looks and behaves as in Teams (#1747)
- `aa2a50f8` feat(calls): say when you speak while your microphone is muted

## Acceptance criteria

- [x] A message with a file or a card can be edited: the engine sends both again, so `holds_unwritable` no longer has to refuse them
- [x] The own status of a personal **Account** can be set
- [x] `HubController` sets the **Call** volume through the **Provider**; 0 mutes the speaker
- [x] A volume control in the **Call Cockpit**: `ui_*.rs` and `main.rs` call that controller method
- [x] `HubController` shows «speaking while muted», who muted you, and who started a recording, in both **InterfaceLanguage**s
- [x] The **Hub** knows who shows a whiteboard or a presented file; a share asks before it ends that too, as it does for a screen (ticket 02)
- [x] The **Call** health shows size, frame rate and bit rate of our own video (`e2ef8a9d`)

## Notes

- The volume belongs to one **Call**. The engine starts every **Call** at 100 %, so nothing is saved.
- Only a Teams Org **Call** has the volume row. Jitsi and SIP do not take the command.
- The service does not say who muted you, so the line reads «Jemand hat dich stummgeschaltet».
- A notice stays until it is closed or no longer true. The mute lines go when the microphone is on again.
- A file or card list the **Hub** cannot read, a mention, and a card between the words still lock the edit.
- The **Presence** choice of the tray now also reaches a connected Teams Personal **Account**.
- The camera handover, the tile widths and the edit of a forward moved to ticket 19.
- Not checked live: ticket 16.
