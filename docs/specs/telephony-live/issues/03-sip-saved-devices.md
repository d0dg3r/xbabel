# 03: SIP uses the saved devices

**What to build:** A SIP **Call** starts on the speaker and microphone saved in **HubCallDevices**. A missing or unknown choice is the system device. A change during that **Call** lasts for the **Call** and does not replace the saved devices. The camera stays unused. Noise suppression and music mode stay off this path. Teams media stays on the path it already has.

**Blocked by:** None (can start immediately). Shares `chats.rs` with 01 and 02, so it runs one at a time with them.

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/hub_call_devices.rs`

**Status:** ready-for-agent

- [ ] The **Hub** starts a SIP **Call** on the saved speaker and microphone. A missing or unknown choice is the system device. **HubTextSize** stays unchanged.
- [ ] Changing speaker or microphone during that **Call** does not replace the saved **HubCallDevices**.
- [ ] The SIP **Call** does not open the saved camera, and it does not apply noise suppression or music mode. A Teams **Call** keeps the media path it already had.
- [ ] Headless test on `HubController` for each checkbox above.
