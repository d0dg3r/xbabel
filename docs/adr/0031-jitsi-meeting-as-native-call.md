# Jitsi Meeting as a Native Call, MeetingStage as Fallback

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

The decision rests on the throwaway spike `spikes/jitsi-native/` on branch `prototype/jitsi-native` (2026-12-08). Without GPUI, a Rust client on the workspace `libwebrtc` joined as a guest on local docker-jitsi-meet and on meet.jit.si, with audio both ways, remote 720p video (AV1, or VP8 on request), **MeetingChat** and a password room. It joined both with and without SSRC rewriting. The spike adds these requirements:

- The client advertises `json-encoded-sources`. Current Jicofo offers no SCTP bridge channel without it, and then no remote media arrives.
- The MUC resource (endpoint id) is the first 8 characters of the server-assigned JID. meet.jit.si refuses any other.
- An E2EE room is not refused. The client only receives noise. The **Hub** falls back when a **Participant**'s presence announces E2EE.
- A lobby falls back to the **MeetingStage**. meet.jit.si's «waiting for host» does not: the **Hub** waits instead.
