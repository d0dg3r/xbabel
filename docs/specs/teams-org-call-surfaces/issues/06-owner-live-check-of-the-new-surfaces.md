# 06: Owner live check of the new surfaces

**What to build:** The owner checks **Hold**, self-**Lobby**, refused admit, **RecordingConsent**, **CallReport**, and a join URL with a message id on a real Teams Org **Account**. This ticket is not a gate for 01–05. See [spec](../spec.md).

**Blocked by:** 01, 02, 03, 04, 05

**Touches:** `docs/specs/teams-org-call-surfaces/spec.md`, `docs/FEATURES.md`, `docs/specs/README.md`

**Status:** ready-for-human

- [ ] Direct 1:1 **Call**: **Hold** and resume; local and remote **Hold** lines match the spec.
- [ ] Meeting: this **Account** waits in the **Lobby**, then is admitted; a refused admit shows once.
- [ ] Meeting that requires **RecordingConsent**: the strip appears; after agree, mute and camera work; the recording hint shows while recording runs.
- [ ] After hangup, **CallReport** shows codec, bitrate, loss, and dropouts when samples exist.
- [ ] Join URL with a message id anchors the channel meeting; a URL without one still joins.
- [ ] Spec close after the owner marks this ticket done: spec `**Status:** done`, README marker dropped, `docs/FEATURES.md` marks the feature done.

## Comments
