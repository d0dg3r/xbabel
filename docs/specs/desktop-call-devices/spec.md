# Feature Spec: Desktop Call Devices

**Status:** ready-for-agent

## Problem Statement

**Settings** can save a microphone, a speaker, and a camera as **HubCallDevices**, but the list comes from a connected call-capable **Account**. With no such **Account**, the Geräte page shows only the system default and says devices appear once an account is connected. The user cannot pick a headset, a microphone, or a camera, and nothing on the page opens those devices. A **Call** can store the choice, and hearing it stays a manual check against a real registrar. A **MeetingStage** keeps the provider's own devices.

## Solution

The Linux desktop session lists microphones, speakers, and cameras, with no **Account**. **HubCallDevices** stay the saved choice. The Geräte page and the **Call** show that same list. A SIP **Call** and a native Teams **Call** start once on the saved choice. A **DeviceCheck** on the Geräte page plays the saved microphone through the saved speaker and shows the saved camera. It is not a **Call**, needs no **Account** and no peer, and releases the devices when it ends. A **MeetingStage** is unchanged.

## User Stories

1. As a user, I want the Geräte page to list the computer's microphones, speakers, and cameras, so that I can pick a headset without a connected **Account**.
2. As a user, I want the system default first on each row, so that a fresh **Hub** still follows the computer.
3. As a user, I want a monitor of an output kept out of the microphone list, so that a loopback of a speaker is not offered as a microphone.
4. As a user, I want virtual devices I route sound through to stay in the list, so that a headset behind such a device can be chosen.
5. As a user, I want the list to load when I open Geräte, so that the rows are filled without an extra step.
6. As a user, I want «Geräte aktualisieren» / "Refresh devices" to load the list again and leave the saved choices, so that updating is not a hidden reset.
7. As a user, I want a newly plugged device to appear after that refresh, so that the page does not watch the bus on its own.
8. As a user, I want the **Call** picker to show the same devices and the same names, so that the headset I saved is the one I see in the **Call**.
9. As a user, I want that list to load when a **Call** becomes active, so that the **Call** starts from the devices that are present.
10. As a user, I want the list with no **Call** and no **Account**, so that **Settings** is enough.
11. As a user, I want an empty computer to leave each row on the system default, so that the page does not invent hardware.
12. As a user, I want that empty state to read «Keine Geräte gefunden» / "No devices found", so that the old account hint is gone.
13. As a user, I want the row labels «Mikrofon», «Lautsprecher», and «Kamera», so that they match the **Call**.
14. As a user, I want the English rows "Microphone", "Speaker", and "Camera", so that they match the **Call**.
15. As a user, I want «Systemstandard» / "System default" and «Systemstandard-Kamera» / "System default camera", so that the page and the **Call** use one phrase.
16. As a user, I want choosing a device to save immediately, so that the page grows no save button.
17. As a user, I want choosing the device that is already saved to change nothing, so that a second click is not a toggle.
18. As a user, I want a fresh **Hub** and a configuration with no **HubCallDevices** to open at the system default for all three, so that an older configuration still loads.
19. As a user, I want an unknown stored value to open as the system default for that role, so that the other roles stay.
20. As a user, I want a saved choice to return on the next launch, so that I do not pick again after a restart.
21. As a user, I want a missing saved device to keep its name and show «Nicht verbunden» / "Not connected", so that the row is not relabelled as the system default.
22. As a user, I want the saved key to remain while the device is absent, so that plugging it back in makes it count again.
23. As a user, I want the page to keep showing the saved choices while a **Call** uses other devices, so that the page does not jump to the temporary choice.
24. As a user, I want a choice in the **Call** to last for that **Call** and leave **HubCallDevices** unchanged, so that a headset for this conversation is not the new default.
25. As a user, I want the saved devices applied once when a **Call** becomes active, so that a later choice in the **Call** is not overwritten.
26. As a user, I want a missing saved device to apply the system default for that role only, so that a missing camera does not drop the microphone.
27. As a user, I want a SIP **Call** to start on the saved microphone and speaker, so that the **Call** uses the headset I kept.
28. As a user, I want a SIP **Call** to leave the camera closed, so that an audio **Call** stays audio.
29. As a user, I want a native Teams **Call** to start on the saved microphone, speaker, and camera, so that Teams uses the same choice.
30. As a user, I want a Teams Org meeting to start on that choice, so that a meeting which is a **Call** follows **HubCallDevices**.
31. As a user, I want a **MeetingStage** to keep the provider's devices, so that a saved camera does not restyle Meet, Zoom, or Jitsi.
32. As a user, I want a Teams Personal scheduled meeting to stay a **MeetingStage**, so that this program does not turn it into a **Call**.
33. As a user, I want a **DeviceCheck** button «Geräteprüfung» / "Device check" on Geräte, so that I can prove the saved devices without placing a **Call**.
34. As a user, I want that check to play the saved microphone through the saved speaker and show the saved camera on the page, so that I hear and see the choice I made.
35. As a user, I want the picture under the camera row, following the saved mirror, so that the image matches a **Call**.
36. As a user, I want the microphone unprocessed, so that noise suppression and music mode stay on the **Call**.
37. As a user, I want the computer's volume, so that the page grows no slider.
38. As a user, I want the running button to read «Prüfung beenden» / "Stop check", so that I can end the check.
39. As a user, I want stop to release the microphone and the camera and leave the saved choice, so that ending the check is not a new save.
40. As a user, I want the picture to disappear when the check ends, so that the camera is not left showing.
41. As a user, I want leaving Geräte to end the check and release the devices, so that the microphone is not open in the background.
42. As a user, I want a new choice during the check to save and switch the check at once, so that I hear and see the device I just set.
43. As a user, I want the sentence «Das Mikrofon kann den Lautsprecher aufnehmen» / "The microphone can pick up the speaker" while the microphone is playing to the speaker, so that I know why a speaker may howl.
44. As a user, I want no echo removal in the check, so that I hear the microphone itself.
45. As a user, I want the check to start with no **Account** and no peer, so that **Settings** is enough.
46. As a user, I want the check to leave the one **Call** free, so that a real **Call** can still be placed.
47. As a user, I want a running **Call** to refuse the check with «Die Geräte sind im Anruf» / "The devices are in the call", so that the microphone is not opened twice.
48. As a user, I want a **Call** that starts during the check to end the check first, so that the **Call** takes the devices.
49. As a user, I want a missing camera to leave the audio check running, so that I can still hear the headset.
50. As a user, I want a missing microphone and speaker to leave the camera running, so that I can still see the picture.
51. As a user, I want no start when the computer has no device for any role, so that an empty page does not pretend to check.
52. As a user, I want a refused microphone or camera permission to leave that role on the system default, show «Die Freigabe für Mikrofon oder Kamera fehlt» / "Microphone or camera permission is missing", and not open that role, so that the other roles still run.
53. As a user, I want that refusal to keep the stored key, so that a later grant brings the saved device back on refresh.
54. As a user, I want a busy role to stay on its saved device, show «Das Gerät wird bereits verwendet» / "The device is in use", and not open that role, so that the other roles still run.
55. As a user, I want unplugging the chosen device during the check to keep the check running, show the saved name with «Nicht verbunden» / "Not connected", and use the system default for that role, so that the stored key remains.
56. As a user, I want a refresh during the check to reload the list, keep the saved keys, and keep the check running, so that refresh is not a stop.
57. As a user, I want every sentence in the active **InterfaceLanguage**, so that German and English do not mix.
58. As a user, I want search for «Mikrofon», «Lautsprecher», or «Kamera» while German is active to open Geräte and mark that row, so that I can jump to it.
59. As a user, I want search for "Microphone", "Speaker", or "Camera" while English is active to do the same, so that the English labels are findable.
60. As a user, I want the other language's label to miss, so that search follows the active **InterfaceLanguage**.
61. As a user, I want search for «Geräteprüfung» or "Device check" to miss, so that the page title and the three rows stay the hits.
62. As a user, I want a **HubBackup** to keep the three choices and an import to restore them, so that the check adds no second store.
63. As a user, I want an import with no **HubCallDevices** to resolve each role to the system default, and to leave the backup's **InterfaceLanguage**, so that an older backup still opens.
64. As a user, I want no second filled gold button and no system dialog, so that the page stays within ADR-0017.

## Implementation Decisions

- **One seam, the Hub controller.** It exposes the saved **HubCallDevices**, the Geräte model (row labels, options, the selected mark, the missing mark, the sentences, refresh), the **DeviceCheck** (idle or running, which roles are open, the picture, the mirror flag, the warning), the **Settings** search hits, and the moment a **Call** becomes active. The shell draws that model. It does not decide which device is saved, which computer list is current, or when a **Call** replaces the check.
- **Computer list.** The controller reads microphones, speakers, and cameras from the desktop session. Tests supply a stand-in for that computer: the list, a refused permission, a busy role, and an unplug. The stand-in is not an **Account** and not a **CallProvider** device list. A monitor of an output is not a microphone. Virtual devices the user routes through stay. The real session is PipeWire on Linux, wired outside the test. There is no device watch.
- **When the list loads.** Opening Geräte loads it. «Geräte aktualisieren» / "Refresh devices" loads it again and does not change the saved keys. A **Call** becoming active loads the same list. The **Call** picker and the page show that list. The hint «Geräte erscheinen mit einem verbundenen anrufsfähigen Account» / "Devices appear once a call-capable account is connected" is gone.
- **Persistence.** The three choices stay on the Hub configuration, each the system default or a device key from the computer. A missing field and an unknown value resolve that role to the system default. Choosing the already saved choice writes nothing. **DeviceCheck** stores nothing. **HubBackup** still copies the configuration. Import uses the same resolve rule and does not change the backup's **InterfaceLanguage**.
- **Call start.** When a **Call** becomes active, the controller applies the saved choice once, through the device commands the in-call pickers already use. It does not apply them again while that **Call** stays up. A missing saved device applies the system default for that role only. The stored key remains. A SIP **Call** applies microphone and speaker and does not open the camera (ADR-0008). A native Teams **Call**, including a Teams Org meeting, applies microphone, speaker, and camera. A **MeetingStage** is not applied. A choice in the **Call** does not write **HubCallDevices**. The page keeps reporting the saved choices.
- **DeviceCheck.** The button is «Geräteprüfung» / "Device check", and «Prüfung beenden» / "Stop check" while running. Start uses the saved devices, or the system default for a role whose saved device is absent. The microphone is played to the speaker with no noise suppression, music mode, or echo removal. The picture is reported with the saved mirror. Stop, leaving Geräte, or a **Call** becoming active ends the check and releases the devices before the **Call** applies its devices. A running **Call** refuses the start. Each role the computer can open runs. No openable role means no start. A refused permission shows the system default for that role, keeps the stored key, shows the permission sentence, and does not open the role. A busy role keeps the saved device on the row, shows the busy sentence, and does not open the role. The other roles still run. Unplug during the check keeps the check, marks that role «Nicht verbunden» / "Not connected", and uses the system default for it. The feedback sentence is shown only while the microphone is playing to the speaker. There is no volume slider and no second filled gold button (ADR-0017).
- **Copy.** Empty: «Keine Geräte gefunden» / "No devices found". **Call** blocks the start: «Die Geräte sind im Anruf» / "The devices are in the call". Feedback: «Das Mikrofon kann den Lautsprecher aufnehmen» / "The microphone can pick up the speaker". Permission: «Die Freigabe für Mikrofon oder Kamera fehlt» / "Microphone or camera permission is missing". Busy: «Das Gerät wird bereits verwendet» / "The device is in use". The active **InterfaceLanguage** picks the sentence.
- **Search.** The three row labels stay the hits, in the active **InterfaceLanguage** only. Choosing a hit opens Geräte and marks the row. The button label is not a hit.
- **No new secret store.** No token is written to plain config, logs, or SQLite (ADR-0004, ADR-0018).

## Testing Decisions

A good test asserts what the Hub controller returns and what the Hub configuration holds. It does not render GPUI, does not open PipeWire, a sound card, a camera, or a portal, and does not place a **Call** against a registrar. The computer is the stand-in the test supplies. Hearing the check and seeing the picture stay manual.

The only automated seam is the Hub controller, exercised the same way **HubCallDevices** and **HubTextSize** are already tested. The shell draws the model and is not a second automated seam. A ticket checkbox that names the visible button names the shell files that call the controller, as the issue tracker requires. The behaviour assertions stay on the controller.

Cover at least: the list comes from the computer stand-in with no **Account**; a monitor of an output is absent from the microphones and a virtual device is present; opening Geräte and refresh load the list and refresh leaves the saved keys; an empty stand-in is the system default on all three rows and the empty sentence, with the old account hint absent; the **Call** picker shows that same list; a saved choice survives a reload; an unknown value for one role is the system default and the other roles stay; choosing the already saved choice writes nothing; a missing saved device keeps its name and «Nicht verbunden» / "Not connected" and keeps its key; a **Call** becoming active applies the saved devices once, and a later moment does not; a missing role applies the system default for that role only; a SIP **Call** applies microphone and speaker and does not open the camera; a native Teams **Call** applies all three; a **MeetingStage** applies none; an in-call choice does not change the stored keys, and the page still reports the saved choices; **DeviceCheck** starts with no **Account**, reports the open roles, and does not occupy the **Call**; stop, leaving the page, and a **Call** becoming active each end the check and release the roles before the **Call** applies devices; a running **Call** refuses the start with the **Call** sentence; a missing camera still opens audio; a missing microphone and speaker still open the camera; no openable role does not start; a refused permission keeps the stored key, shows the system default and the permission sentence, and does not open that role while the others run; a busy role keeps the saved row, shows the busy sentence, and does not open that role; unplug during the check keeps it running, marks the role not connected, and uses the system default for that role; a choice during the check saves and the check reports the new device; the feedback sentence is present only while the microphone plays to the speaker; noise suppression and music mode are not part of the check; the mirror flag on the picture is the saved one; German and English copy match the sentences above; search hits an active-language row label and misses the button label and the other language; a **HubBackup** of a non-default choice imports back to that choice and keeps the backup's **InterfaceLanguage**.

## Out of Scope

- A device list on Windows or macOS.
- A device watch that updates the list without refresh.
- Applying **HubCallDevices** to a **MeetingStage**, a Teams sign-in window, or any provider page.
- Opening the camera on a SIP **Call**.
- A separate device choice per **Account** or per **Context**.
- Noise suppression, music mode, a volume slider, echo removal, and a ringtone or ring device.
- A screen-share device.
- Making **DeviceCheck** a **Call**, or giving it a peer, a registrar, or its own store.
- A search hit for the check button.
- A second automated seam that opens a sound card or a camera.
- A new **Settings** area, a save button, a system dialog, or a second filled gold button.

## Further Notes

- Glossary: **HubCallDevices**, **DeviceCheck**, **Call**, **MeetingStage**, **Settings**, **Account**, **InterfaceLanguage**, **HubBackup**.
- ADR-0029 is this decision. ADR-0003 keeps the **MeetingStage** on the provider page. ADR-0008 keeps SIP audio-only. ADR-0002 is Linux first. ADR-0017 is the single filled gold button. ADR-0004 and ADR-0018 keep tokens off plain disk.
- This replaces the list source in [`settings-hub-call-devices`](../settings-hub-call-devices/spec.md) and the account empty hint on the Geräte page from [`hub-reference-surfaces`](../hub-reference-surfaces/issues/06-settings-devices.md). The saved-choice, one-time apply, in-call override, and **HubBackup** rules from those specs stay.
- `docs/HANDOFF.md` is not the work list.
