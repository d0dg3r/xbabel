# Jitsi Meeting as a Native Call, MeetingStage as Fallback

Status: proposed. It becomes accepted when the `spikes/jitsi-native/` spike passes, and is dropped if it fails.

A Jitsi meeting runs in the **MeetingStage** today ([ADR-0003](0003-hybrid-calling-and-meeting-stage.md)). We want it to be a **Call** instead: the same cockpit, call devices ([ADR-0029](0029-computer-lists-call-devices.md)), mute and focus as Teams and SIP, with the **Participant** list, dominant speaker and **MeetingChat** in the **Hub**. So the **Hub** joins Jitsi natively from Rust, in a new **Provider** crate `crates/xbabel-jitsi` on the workspace `libwebrtc`, and opens the same meeting in the **MeetingStage** with a short notice when a native join is not possible. This overrides ADR-0003 for Jitsi only. Research: [docs/research/jitsi-native-client.md](../research/jitsi-native-client.md).

## Considered Options

- **Keep Jitsi in the MeetingStage (ADR-0003):** rejected for the daily case. The meeting stays outside the **Call** model, and the **Hub** sees no **Participant**s or chat.
- **Full native parity (E2EE, lobby, breakout rooms):** rejected. E2EE key exchange (Olm, Jitsi's own frame format) and breakout rooms cost a multiple of the base join, and every Jitsi release can move them. These rooms fall back to the **MeetingStage**.
- **Vendor gst-meet:** rejected. Alpha, unmaintained since 2024-10, GStreamer media instead of our `libwebrtc`, and it lacks the capabilities current Jicofo expects (source names, SSRC rewriting). We study it, we do not ship it.
- **Put Jitsi into `vendor/teams-engine/crates/calling`:** rejected. That crate is the Teams engine. Shared code moves out only once it really exists twice.

## Consequences

Scope of the first version: audio and single-layer VP8 video, guest join by link (no **Account**), password rooms, **MeetingChat**, reactions shown but not sent. Screen sharing comes next. E2EE, lobby and breakout rooms stay in the **MeetingStage**.

Target servers are self-hosted Jitsi (docker-jitsi-meet, company instances). meet.jit.si is best effort for guest join only. Creating a room there needs a browser sign-in, which is the **MeetingStage**'s job. A JWT **Account** comes when a concrete server requires it.

Jitsi gives no compatibility promise, and Jicofo can refuse clients that lack a required capability. The native path must detect that refusal and fall back, never leave the user outside the meeting. The fallback is automatic. A setting «Jitsi immer in der MeetingStage öffnen» (off by default) covers a release that breaks the native path without a refusal the **Hub** can detect.

The spike must show, without GPUI: a Rust client joins a room on local docker-jitsi-meet, audio flows both ways, a browser **Participant**'s video arrives, then the same as a guest on meet.jit.si. If that cannot meet the current server requirements (SSRC rewriting included), this ADR is dropped and Jitsi stays in the **MeetingStage**.
