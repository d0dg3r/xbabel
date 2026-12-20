# 10: Live call test of the synced engine

**What to build:** The owner checks the synced engine in real Teams Org **Call**s, following `docs/agents/live-call-test.md`, and closes the spec when it holds. See [spec](../spec.md).

**Blocked by:** 06, 07, 09, 11

**Touches:** `docs/FEATURES.md`, `docs/specs/README.md`, `docs/specs/teams-engine-upstream-calls/spec.md`

**Status:** ready-for-human

- [ ] Direct **Call**: the other side shares a window first, then we share; and the other order. Both shares show.
- [ ] Direct **Call**: Teams refuses our share once; the next share works.
- [ ] Direct **Call** with a share running: add a third person; the **Call** stays up and becomes a group **Call**.
- [ ] Group **Call** or meeting: remote share and cameras show; our share does not take over the remote share.
- [ ] Hold and resume while the other side shares: video and share return.
- [ ] VPN switch or network change during a **Call**: the **Call** recovers, participants and media come back.
- [ ] Camera menu lists only usable cameras; a background is covered from the first frame; on a VA-API machine the diagnostics log shows hardware encode and decode.
- [ ] Noise suppression off: the microphone is not louder or echoing.
- [ ] Ledger has no `pending` row left.
- [ ] Spec closed: spec `**Status:** done`, the `ready-for-agent` marker dropped from `docs/specs/README.md`, `docs/FEATURES.md` marks the feature done.
