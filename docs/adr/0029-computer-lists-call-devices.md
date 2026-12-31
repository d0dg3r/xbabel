# The Computer Lists Call Devices

**HubCallDevices** stored a microphone, a speaker, and a camera, but the list came from a connected call-capable **Account**. With no such **Account**, **Settings** showed only the system default, and nothing on the page opened the devices. The Linux desktop session (PipeWire) now lists them. A **Call** starts from the saved choice. A **DeviceCheck** on the Geräte page plays and shows those devices and is not a **Call**.

## Considered Options

- **Keep the list on the call-capable Account:** rejected. The page stayed empty until Teams or SIP was connected, and the headset the user hears is the computer's device, not the provider's.
- **Make the check a Call:** rejected. It would take the one **Call**, need an **Account** or a registrar, and block a real **Call**.
- **Apply the saved devices to a MeetingStage:** rejected. ADR-0003 leaves Meet, Zoom, and Jitsi on the provider page.

## Consequences

- The session lists microphones, speakers, and cameras. A monitor of an output is not a microphone. Virtual devices the user routes through stay. The list loads when Geräte opens, on explicit refresh, and when a **Call** becomes active. There is no device watch.
- A SIP **Call** and a native Teams **Call** start once on the saved devices. A Teams Org meeting is a **Call** and starts on them. A **MeetingStage** does not. A choice during the **Call** does not replace **HubCallDevices**.
- **DeviceCheck** runs on the Geräte page, releases the devices when the user leaves, and ends if a **Call** starts. A **Call** with video in the Teams Engine goes on with the camera of the check, so the check opens the camera with the engine; while such a **Call** rings, the camera stays open and only the sound is released. A missing permission, a busy device, or a missing saved device affects that role only. Noise suppression and music mode stay on the **Call**.
- Automated tests drive the **Hub** controller with a stand-in for the computer. They do not open a sound card or a camera. Hearing the check and seeing the picture stay manual.
- The feature spec is [`desktop-call-devices`](../specs/desktop-call-devices/spec.md).
