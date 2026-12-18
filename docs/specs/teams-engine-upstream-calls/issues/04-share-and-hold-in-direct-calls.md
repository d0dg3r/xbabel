# 04: Screen share and hold in direct Calls

**What to build:** In a direct **Call** the user can share with someone on Teams desktop without their camera stopping, share again after Teams refused a share, keeps one share with its settings retried, reuses an idle presentation line, and can add someone while sharing without the **Call** ending. Video resumes after hold, also when hold overlaps a remote offer; a held **Call** drops a stale screen frame when the sharer changes; a meeting share that cannot resume stops cleanly; incoming group **Call**s show the shared screen and cameras. See [spec](../spec.md).

**Blocked by:** 03, and outside this spec: `fix/screen-share-modalities` (ScreenViewer modalities follow-up) merged into main

**Touches:** `vendor/teams-engine/crates/calling/src/call/peer_sdp.rs`, `vendor/teams-engine/crates/calling/src/call/signaling_loop.rs`, `vendor/teams-engine/crates/calling/src/call/escalation.rs`, `vendor/teams-engine/crates/calling/src/call/share_carry.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/crates/calling/src/call/media_ticks.rs`, `vendor/teams-engine/crates/calling/src/sdp.rs`, `vendor/teams-engine/crates/calling/src/video_send.rs`, `vendor/teams-engine/crates/calling/src/video_receive.rs`, `vendor/teams-engine/crates/calling/src/video_layout.rs`, `vendor/teams-engine/crates/calling/src/video_frame.rs`, `vendor/teams-engine/crates/calling/src/notices.rs`

**Status:** ready-for-agent

**Upstream commits:**

- `31df024b` fix(calling): reuse an idle presentation line in direct calls (#273)
- `eef567d7` fix(calling): share your screen in direct calls from Teams desktop without stopping their camera (#456)
- `50d734f4` fix(calling): sharing again after Teams refused a share works in direct calls (#458)
- `8435748a` fix(calling): keep one screen share and retry its settings in direct calls (#469)
- `aac08478` fix(calling): resume the other person's video after holding a direct call (#470)
- `06c766d3` fix(calling): stop requesting video when the other person stops sending on resume (#479)
- `60906b50` fix(calling): incoming group calls show the shared screen and cameras (#481)
- `650c0754` fix(calling): restore incoming video when hold overlaps a remote offer (#507)
- `ee2d6e88` fix(calling): stop a meeting screen share that cannot resume sending (#511)
- `651cdfaf` fix(calls): a held call drops a pending screen frame when the sharer changes (#610)
- `08473cd8` fix(calls): adding someone while you share no longer ends the call (#783)

- [ ] **Provider** `calling`: our tests for ScreenViewer and ScreenSharer modalities (answers, offers, new-peer offer) and for the screen line staying one line pass after every pick; where an upstream pick re-folds the screen line or sends Audio-only modalities, ours wins and the ledger row says `adapted`.
- [ ] The idle-line reuse (`31df024b`) and the share retry (`08473cd8`) never pick the line that carries the remote share: a red test at the `calling` seam first if the unfolded screen line lets them.
- [ ] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [ ] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [ ] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [ ] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.
