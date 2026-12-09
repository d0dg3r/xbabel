# Feature Spec: Live Telephony

**Status:** done (2026-12-09). Ticket 02 closed with call-tones 01.

## Problem Statement

The **Hub** already tracks one **Call**, offers Answer, Reject, Mute, and Hangup, and stores speaker and microphone on **HubCallDevices**. None of that reaches the desktop. There is no StatusNotifier tray, no global shortcut, and no SIP audio. A test double records the tray and the shortcuts. A fake registrar stands in for SIP. A ringing **Call** is silent, and a shortcut pressed in another application does nothing.

## Solution

On Linux, the **Hub** binds a StatusNotifier tray and the three global shortcuts when it starts. The tray shows Idle, Ringing, and In Call for the one **Call**, whether that **Call** is SIP or Teams, and its actions are the actions the **Hub** already has. A click raises the **Hub**. Shortcuts are Mute, Answer, and Hangup through the XDG desktop portal GlobalShortcuts (ADR-0024), using the chords the **Hub** already stored, and they never take `Ctrl+K`.

SIP playback and capture use the saved speaker and microphone, or the system device when the choice is missing. A change during a SIP **Call** lasts for that **Call** only. The ringtone is one short tone built into the **Hub**, on that speaker. It stays silent when the **Hub**-wide notification sound is off, and when Quiet Hours for the active **Context** apply. Shortcuts on a ringing or active **Call** still work.

A missing tray service or a missing portal does not stop the **Hub**. One sentence in the active **InterfaceLanguage** says what is missing. One rejected shortcut leaves the other two bound. The automated proof that SIP audio left the SIP crate is samples at a virtual sink. Hearing it, and a call through a real registrar, stay a manual check.

## User Stories

1. As a user, I want a tray icon when the **Hub** starts, so that telephony state is visible without focusing the window.
2. As a user, I want that icon to show Idle when no **Call** is up, so that a quiet **Hub** looks idle.
3. As a user, I want that icon to show Ringing while a **Call** is ringing, so that I can see the ring from another application.
4. As a user, I want that icon to show In Call while a **Call** is up, so that I can see that the **Hub** holds the line.
5. As a user, I want Answer, Reject, Mute, and Hangup on the tray, so that the desktop offers the same controls as the **Hub**.
6. As a user, I want those tray actions to drive the same **Call** controls as the in-app surface, so that the tray cannot take a different path.
7. As a user, I want a tray action with no **Call** to report the sentence the **Hub** already uses for that action, so that a click on Idle does not invent a second error.
8. As a user, I want a click on the tray to raise the **Hub** window, so that I can open the **Call** from the icon.
9. As a user, I want the tray to follow the one **Call** the **Hub** allows, so that SIP and Teams share one icon and one state.
10. As a user, I want a second **Call** to keep the existing single-**Call** rule, so that the live tray does not add a second line.
11. As a user, I want Mute, Answer, and Hangup bound as global shortcuts when the **Hub** starts, so that they work while another application is focused.
12. As a user, I want those shortcuts to use the chords the **Hub** already stored, so that a change I already made is the binding that grabs.
13. As a user, I want the defaults to stay the media mute key, `Super+Shift+A`, and `Super+Shift+H`, so that a fresh **Hub** matches the binding I already have.
14. As a user, I want those shortcuts to leave `Ctrl+K` to the command palette, so that search still opens.
15. As a user, I want the first bind to be allowed to ask the compositor once, so that Wayland can grant a global shortcut.
16. As a user, I want a shortcut press to dispatch the same **Call** control as the tray, so that the key and the icon agree.
17. As a user, I want the **Hub** to start and place **Call**s when the tray service is missing, so that a desktop without a tray is still a **Hub**.
18. As a user, I want one sentence in the active **InterfaceLanguage** when the tray service is missing, so that the absence is explained.
19. As a user, I want the **Hub** to start and place **Call**s when the shortcut portal is missing or the permission is denied, so that a refused grant is not a failed launch.
20. As a user, I want one sentence in the active **InterfaceLanguage** when no shortcut surface is bound, so that the existing missing-surface sentence is the one I read.
21. As a user, I want one rejected shortcut to leave the other two bound, so that a compositor that takes the media key does not drop Answer and Hangup.
22. As a user, I want that missing-service sentence in German when German is active, and in English when English is active, so that the **InterfaceLanguage** still owns the copy.
23. As a user, I want switching **InterfaceLanguage** to switch that sentence and leave the bindings in place, so that language and shortcuts stay separate.
24. As a user, I want SIP playback on the speaker saved in **HubCallDevices**, so that a **Call** uses the speaker I chose.
25. As a user, I want SIP capture on the microphone saved in **HubCallDevices**, so that a **Call** uses the microphone I chose.
26. As a user, I want a missing or unknown speaker or microphone to mean the system device, so that an older configuration still has sound.
27. As a user, I want the saved camera left unused by SIP, so that an audio **Call** does not open a camera.
28. As a user, I want a speaker or microphone change during a SIP **Call** to last for that **Call** only, so that the saved **HubCallDevices** stay what the page holds.
29. As a user, I want Teams media to keep the path it already has, so that this program does not move Teams audio.
30. As a user, I want noise suppression and music mode to leave the SIP path untouched, so that those choices stay on the path that already owns them.
31. As a user, I want one short ringtone built into the **Hub**, so that a ring does not depend on a desktop sound theme.
32. As a user, I want that ringtone on the saved speaker, so that the ring and the **Call** share one output.
33. As a user, I want no ringtone file picker, so that the tone stays the one the **Hub** ships.
34. As a user, I want no ringtone when the **Hub**-wide notification sound is off, so that one switch silences the ring.
35. As a user, I want no ringtone when Quiet Hours for the active **Context** apply, so that the existing hours still gate the ring.
36. As a user, I want shortcuts on a ringing or active **Call** to keep working during Quiet Hours and while the notification sound is off, so that silence is not a locked line.
37. As a user, I want a SIP loopback **Call** to deliver audio samples to a virtual sink, so that the SIP crate is proven without a sound card.
38. As a user, I want that proof to need no registrar and no D-Bus session, so that a test run stays hermetic.
39. As a user, I want hearing the loopback on real speakers to stay a manual check, so that a machine without a device can still pass.
40. As a user, I want a call through a real registrar to stay a manual check, so that CI never needs a PBX password.
41. As a user, I want the SIP password to stay in the OS keyring, so that the live path writes no secret to a plain file.
42. As a user, I want a failed SIP registration to leave calendar, chat, and the other **Call** state in place, so that a bad registrar does not take down the **Hub**.
43. As a user, I want this program on Linux only, so that Windows and macOS trays are not pretended here.

## Implementation Decisions

- **Two existing seams.** The **Hub** controller reports tray state, tray and shortcut actions, the missing-service sentences, ringtone gating, and the speaker and microphone a SIP **Call** starts with. The SIP crate proves that a local loopback delivers samples to a virtual sink. StatusNotifier and the portal are wired at process start and are not a third test seam.
- **Bind at start.** Tray and shortcuts attach when the **Hub** starts. The shortcut path is the XDG desktop portal GlobalShortcuts (ADR-0024). The tray is a StatusNotifier item. The stored chords are the chords that bind. Defaults stay the media mute key, `Super+Shift+A`, and `Super+Shift+H`. `Ctrl+K` is never bound.
- **One Call.** Tray state is Idle, Ringing, or In Call for the single **Call** the **Hub** already allows, SIP or Teams. Tray actions and shortcut dispatches call the same controls the in-app surface calls, including Reject on the tray. A tray action with no **Call** returns the sentence the **Hub** already returns for that action.
- **Degraded desktop.** A missing tray service, a missing portal, or a denied portal permission leaves the **Hub** running. The tray failure and the shortcut failure are separate sentences in the active **InterfaceLanguage**. One rejected binding does not remove the other two. There is no system dialog.
- **SIP devices.** Playback and capture read the saved speaker and microphone. A missing or unknown choice is the system device. The camera is not opened. A change during the **Call** is not written back to **HubCallDevices**. Noise suppression and music mode are not applied on this path. Teams media is not retargeted.
- **Ringtone.** One built-in tone, played to the saved speaker. It does not play when the **Hub**-wide notification sound is off, and it does not play when Quiet Hours for the active **Context** apply. Those hours stay the hours the **Hub** already stores. Shortcuts are not gated by either switch.
- **Proof.** The SIP crate test runs two local endpoints and asserts that samples reach a virtual sink. It does not open a sound card, a session bus, or a registrar. Ears on a real device, and a call through a real registrar, are manual. G.711 and audio-only stay as ADR-0008 left them.
- **Secrets and scope.** The SIP password stays in the OS keyring. No Teams token is written to a plain file. TLS, TURN, Hold, SIP video, and a PBX admin surface are not part of this program.

## Testing Decisions

A good test asserts what the **Hub** reports and what the SIP crate emits. It does not draw GPUI, does not open a sound card, does not talk to D-Bus, and does not register with a PBX.

- **Hub controller.** Tray state follows the **Call**. Answer, Reject, Mute, and Hangup from the tray, and Mute, Answer, and Hangup from a shortcut, hit the same controls as the in-app surface. A tray action with no **Call** returns the existing sentence. A missing tray service and a missing shortcut surface each return one sentence in the active **InterfaceLanguage**, and the **Hub** still places a **Call**. One rejected binding leaves the other two. The ringtone is suppressed when the notification sound is off and when Quiet Hours apply, and a shortcut still dispatches during that silence. A SIP **Call** reports the saved speaker and microphone, or the system device when the choice is missing, and a mid-**Call** change does not replace **HubCallDevices**. Prior art is the tray and hotkey tests on the recording doubles.
- **SIP crate.** A local loopback delivers samples to a virtual sink. The fake registrar and the fake **CallProvider** remain the doubles the **Hub** tests use. Prior art is the in-memory SIP provider and Spike D's loopback shape, minus any claim about a real device.
- **Not a seam.** StatusNotifier and the portal grab have no automated test. The recording tray and the recording shortcuts stay the doubles.

## Out of Scope

- Windows and macOS tray or shortcut implementations.
- TLS, `sips:`, TURN, Hold, SIP video, and a SIP-to-WebRTC bridge.
- A PBX admin surface, busy lamps, call park, and transfer.
- Noise suppression, music mode, and camera on the SIP path.
- Retargeting Teams media.
- A ringtone picker or a desktop sound theme.
- Putting **Call** audio or tray state into a **HubBackup**.
- An agent placing a **Call** on its own.

## Further Notes

- Glossary: **Hub**, **Call**, **Account**, **Context**, **HubCallDevices**, **InterfaceLanguage**, **MeetingStage**, **NativeCall**, **Session**.
- ADR-0024 is the portal decision. ADR-0008 stays the SIP stack and the audio-only rule. ADR-0002 stays Linux first. ADR-0003 stays the single active **Call** beside a **MeetingStage**.
- [`telephony-focus`](../telephony-focus/spec.md) remains the done seam for tray state, shortcut chords, and the fake SIP path. This spec wires those seams to a live desktop and to samples.
- README roadmap row 7 points here. `docs/HANDOFF.md` is not the work list.
