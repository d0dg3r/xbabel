# 03: RecordingConsent and recording hint

**What to build:** When a Teams Org meeting requires **RecordingConsent**, the cockpit shows a strip with «Zustimmen». Mute and camera stay blocked until consent. While the cloud recording runs, the cockpit shows «Aufzeichnung». See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call/engine_event.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`, `crates/xbabel-app/src/controller/interface_language/copy_call_cockpit.rs`

**Status:** ready-for-agent

- [ ] `xbabel-teams`: consent-required, recording-running, and **RecordingConsent** map between engine and **Hub**; start and stop of cloud recording stay unmapped; there is no refuse-consent command.
- [ ] `HubController`: the strip appears when consent is required at join or later; «Zustimmen» / «Agree» sends **RecordingConsent**; consent failure and «consent first» show on the strip; hangup stays available.
- [ ] `HubController`: while consent is required, unmute and camera stay blocked; **RecordingConsent** does not count as **TranscriptConsent**.
- [ ] `HubController`: «Aufzeichnung» / «Recording» shows while the cloud recording runs and hides when it stops.
- [ ] `ui_call_cockpit/dial.rs`: the **RecordingConsent** strip sits under the toolbar and above the **TranscriptConsent** strip when both are open; the **TranscriptConsent** strip stays.
- [ ] Headless test at the seam each checkbox names.

## Comments
