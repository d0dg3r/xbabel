# Feature Spec: Settings Hub Call Devices

**Status:** ready-for-agent

## Problem Statement

During a **Call**, the **Hub** can pick a microphone, a speaker, and a camera. That choice lives only in memory. The next launch and the next **Call** start again from the system default. **Settings** has no place to keep the choice. A **MeetingStage** stays the provider's own page and keeps its own devices.

## Solution

**Settings** gains a Hub card, «Anrufgeräte», with one saved choice each for microphone, speaker, and camera. Together those choices are the **HubCallDevices**. Each is the system default or one device. The choice is saved with the Hub configuration, applies immediately, and is set once when a **Call** becomes active. A choice made in the **Call** lasts for that **Call** and does not rewrite the card. A missing device keeps its saved name, shows «Nicht verbunden», and the **Call** uses the system default for that role until the device returns. A **HubBackup** carries the three choices.

## User Stories

1. As a user, I want a card «Anrufgeräte» in the Hub area of **Settings**, so that microphone, speaker, and camera have one home.
2. As a user, I want the English card title "Call devices", so that the title follows the active **InterfaceLanguage**.
3. As a user, I want the card in the Hub area, so that it is not a new **Settings** area and not a control on an **Account** card.
4. As a user, I want one microphone, one speaker, and one camera for the whole **Hub**, so that **Work** and **Personal** do not keep separate devices.
5. As a user, I want each choice to start as the system default, so that a fresh **Hub** uses the operating system's device.
6. As a user, I want a configuration with no **HubCallDevices** to open at the system default for all three, so that an older configuration still loads.
7. As a user, I want an unknown stored value to open as the system default for that role, so that there is no third state.
8. As a user, I want choosing a device to save immediately, so that the card grows no save button.
9. As a user, I want no second filled gold button, so that the card stays within ADR-0017.
10. As a user, I want choosing the device that is already saved to change nothing, so that a second click is not a toggle.
11. As a user, I want the German rows to read «Mikrofon», «Lautsprecher», and «Kamera», so that they match the **Call**.
12. As a user, I want the English rows to read "Microphone", "Speaker", and "Camera", so that they match the **Call**.
13. As a user, I want the audio system-default label to stay «Systemstandard» / "System default", so that the card and the **Call** use one phrase.
14. As a user, I want the camera system-default label to stay «Systemstandard-Kamera» / "System default camera", so that the card and the **Call** use one phrase.
15. As a user, I want «Geräte aktualisieren» / "Refresh devices" to load the list again, so that a newly plugged device can appear.
16. As a user, I want that refresh to leave the saved choices as they were, so that updating the list is not a hidden reset.
17. As a user, I want the list while a **Call** is up to come from that **Call**'s **Account**, so that the card and the cockpit see the same devices.
18. As a user, I want the list with no **Call** up to come from the first connected call-capable **Account**, so that I can choose before I dial.
19. As a user, I want the list to be available without placing a **Call**, so that **Settings** is enough.
20. As a user, I want only the system default, plus the hint that devices appear once a call-capable **Account** is connected, when none is connected, so that an empty **Hub** does not invent hardware.
21. As a user, I want that German hint to read «Geräte erscheinen mit einem verbundenen anrufsfähigen Account», so that the empty state is one sentence.
22. As a user, I want that English hint to read "Devices appear once a call-capable account is connected", so that the empty state is one sentence.
23. As a user, I want a saved choice to return on the next launch, so that I do not pick again after a restart.
24. As a user, I want a **Call**, once it becomes active, to take the saved microphone, speaker, and camera, so that the **Call** starts on the devices I kept.
25. As a user, I want that apply to happen once, so that a later choice in the **Call** is not overwritten while the **Call** stays up.
26. As a user, I want a choice in the **Call** to last for that **Call**, so that a headset for this conversation does not have to become the new default.
27. As a user, I want a choice in the **Call** to leave the saved **HubCallDevices** unchanged, so that the next **Call** starts from the card again.
28. As a user, I want the card to keep showing the saved choices while a **Call** uses other devices, so that the card does not jump to the temporary choice.
29. As a user, I want a missing saved device to keep its name on the card, so that I still see what I had chosen.
30. As a user, I want «Nicht verbunden» / "Not connected" beside that name, so that the absence is visible.
31. As a user, I want the card not to switch that row to the system-default label, so that the saved device and the fallback stay distinct.
32. As a user, I want the **Call** to use the system default for a missing role only, so that a missing camera does not also drop the microphone.
33. As a user, I want the saved key to remain while the device is absent, so that plugging it back in makes it count again.
34. As a user, I want search for «Mikrofon», «Lautsprecher», or «Kamera» while German is active to hit that row, so that I can jump to it.
35. As a user, I want search for "Microphone", "Speaker", or "Camera" while English is active to hit that row, so that the English labels are findable.
36. As a user, I want search to use the active **InterfaceLanguage**, so that the inactive language's label is not a second hit.
37. As a user, I want that hit to open the Hub area and mark the row, so that the search lands on the control.
38. As a user, I want a **HubBackup** to include the three choices, so that a sealed copy remembers the devices.
39. As a user, I want an import to restore them, so that the **Hub** comes back with the same devices.
40. As a user, I want an import of a backup with no **HubCallDevices** to resolve each role to the system default, so that an older backup still opens.
41. As a user, I want the **InterfaceLanguage** in that backup to stay whatever the backup stored, so that restoring devices does not switch language.
42. As a user, I want noise suppression and music mode to stay in the **Call**, so that this card does not absorb them.
43. As a user, I want a **MeetingStage** to keep the provider's own devices, so that a saved camera does not restyle Meet, Zoom, or Jitsi.
44. As a user, I want no system dialog, so that the choice is made on the card.

## Implementation Decisions

- **One seam, the Hub controller.** It exposes the saved **HubCallDevices**, the action that sets one role, the card model (titles, row labels, options, the selected mark, the missing mark, the empty hint, and refresh), the **Settings** search hits for the three rows, and the moment a **Call** becomes active. The GPUI shell draws that model on a Hub studio card and does not decide which device is saved, which **Account** supplies the list, or when a **Call** is switched onto the saved devices.
- **Persistence.** The three choices live on the Hub configuration. Each is the system default or a device key. A missing field and an unknown value resolve that role to the system default. An older configuration without the fields still loads. Choosing the already saved choice writes nothing.
- **Card.** The card title is «Anrufgeräte» or "Call devices". Row labels and the system-default labels are the ones the **Call** already uses, plus «Kamera» / "Camera" for the camera row. «Geräte aktualisieren» / "Refresh devices" reloads the list and does not change the saved choices. No save button, no system dialog, and no second filled gold button (ADR-0017).
- **List.** While a **Call** is active, the list is refreshed from that **Call**'s **Account**. Otherwise it is refreshed from the first connected call-capable **Account**, without placing a **Call**. When no call-capable **Account** is connected, the options are only the system default and the hint «Geräte erscheinen mit einem verbundenen anrufsfähigen Account» / "Devices appear once a call-capable account is connected".
- **Call start.** When a **Call** becomes active, the controller applies the saved microphone, speaker, and camera once, through the same device commands the in-call pickers already use. It does not apply them again while that **Call** stays up. A role whose saved device is absent from the refreshed list is applied as the system default. The other roles are unaffected. The stored key is kept.
- **In-call choice.** Selecting a device in the **Call** changes the live device for that **Call** only. The saved **HubCallDevices** stay. The card model continues to report the saved choices and their missing marks, not the live override.
- **Missing row.** The card keeps the saved device's name and adds «Nicht verbunden» / "Not connected". It does not relabel that row as the system default.
- **Search.** The row labels are **Settings** field labels. Search matches the active **InterfaceLanguage**. Choosing a hit opens the Hub area and marks that row.
- **HubBackup.** Create copies the Hub configuration, so the stored **HubCallDevices** are inside the sealed backup. Import restores them through the same resolve rule. A backup with no **HubCallDevices** resolves each role to the system default. The **InterfaceLanguage** in the backup is left as the backup stored it. Sealing and the passphrase stay as they are.
- **No new ADR.** Dark mode, Inter, gold, and a single filled gold button stay (ADR-0017). No token is written to plain config, logs, or SQLite (ADR-0004, ADR-0018).

## Testing Decisions

A good test asserts what the Hub controller returns and what the Hub configuration holds after a choice, a reload, a search choice, a **Call** becoming active, an in-call device change, and a **HubBackup** import. It does not render GPUI, does not launch Chromium, and does not treat a provider device list as a second public seam. Device lists are supplied through the existing call-provider fake.

The only seam is the Hub controller, exercised the same way **Call** device pickers and **HubTextSize** are already tested.

Cover at least: a fresh controller reports the system default for all three roles; setting a microphone, a speaker, and a camera stores those keys and the next read returns them; setting the already saved choice leaves the configuration unchanged; a reload with no **HubCallDevices** is the system default; an unknown value for one role is the system default and the other roles stay; a saved choice is still saved on the next boot; German and English card copy match the labels above; refresh replaces the option list and leaves the saved keys; with a **Call** up, the list is the one refreshed from that **Call**'s **Account**; with no **Call** and a connected call-capable **Account**, the list is refreshed from the first such **Account**; with none connected, the options are only the system default and the hint; when a **Call** becomes active, the saved devices are applied once; a saved device absent from the list applies the system default for that role only and the stored key remains; a later in-call selection does not change the stored keys and does not get overwritten while the **Call** stays up; the card model during that **Call** still reports the saved choices; a missing saved device is named and marked «Nicht verbunden» / "Not connected"; search for an active-language row label hits that row and choosing it opens the Hub area with the row marked; the inactive language's label does not hit; a **HubBackup** of a non-default choice imports back to that choice and keeps the backup's **InterfaceLanguage**; a backup with no **HubCallDevices** imports as the system default.

Shell drawing follows the controller model. It is not a second automated seam.

## Out of Scope

- A separate device choice per **Account** or per **Context**.
- Applying **HubCallDevices** to a **MeetingStage**, a Teams sign-in window, or any provider page.
- Noise suppression, music mode, and the rest of the in-call audio popover beyond the three device rows.
- A screen-share device, a ringtone, or a ring device.
- Rewriting the in-call pickers. They stay, and they do not save.
- Notification sounds, autostart, which section opens on launch, sync interval, and time zone.
- A new **Settings** area, a save button, or a system dialog.

## Further Notes

- Glossary: **HubCallDevices** (the **Hub**'s saved microphone, speaker, and camera, each the system default or one device; a **Call** starts from them; a choice during the **Call** does not replace them; they do not apply to a **MeetingStage**), **Call**, **Settings**, **Account**, **InterfaceLanguage**, **HubBackup**, **MeetingStage**.
- ADR-0017: dark mode, Inter, gold as the only brand accent, at most one filled gold button on the front surface. ADR-0004 and ADR-0018: secrets stay in the OS keyring; Teams tokens stay off plain disk.
- This is program step 4 after [`settings-hub-text-size`](../settings-hub-text-size/spec.md). Later, each its own spec: (5) notifications, (6) startup, (7) sync interval and time zone.
- `docs/HANDOFF.md` is not the work list.
