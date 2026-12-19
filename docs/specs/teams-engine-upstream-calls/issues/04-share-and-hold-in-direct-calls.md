# 04: Screen share and hold in direct Calls

**What to build:** In a direct **Call** the user can share with someone on Teams desktop without their camera stopping, share again after Teams refused a share, keeps one share with its settings retried, reuses an idle presentation line, and can add someone while sharing without the **Call** ending. Video resumes after hold, also when hold overlaps a remote offer; a held **Call** drops a stale screen frame when the sharer changes; a meeting share that cannot resume stops cleanly; incoming group **Call**s show the shared screen and cameras. See [spec](../spec.md).

**Blocked by:** 03, and outside this spec: `fix/screen-share-modalities` (ScreenViewer modalities follow-up) merged into main

**Touches:** `vendor/teams-engine/crates/calling/src/call/peer_sdp.rs`, `vendor/teams-engine/crates/calling/src/call/signaling_loop.rs`, `vendor/teams-engine/crates/calling/src/call/escalation.rs`, `vendor/teams-engine/crates/calling/src/call/share_carry.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/crates/calling/src/call/media_ticks.rs`, `vendor/teams-engine/crates/calling/src/sdp.rs`, `vendor/teams-engine/crates/calling/src/video_send.rs`, `vendor/teams-engine/crates/calling/src/video_receive.rs`, `vendor/teams-engine/crates/calling/src/video_layout.rs`, `vendor/teams-engine/crates/calling/src/video_frame.rs`, `vendor/teams-engine/crates/calling/src/notices.rs`

**Status:** done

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

- [x] **Provider** `calling`: our tests for ScreenViewer and ScreenSharer modalities (answers, offers, new-peer offer) and for the screen line staying one line pass after every pick; where an upstream pick re-folds the screen line or sends Audio-only modalities, ours wins and the ledger row says `adapted`.
- [x] The idle-line reuse (`31df024b`) and the share retry (`08473cd8`) never pick the line that carries the remote share: a red test at the `calling` seam first if the unfolded screen line lets them.
- [x] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [x] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [x] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [x] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.

## Comments

- 11 upstream commits in ticket order, each one commit with its upstream subject, author and an `Upstream:` trailer. `IMPORT_SHA` stays `cbff89cc`.
- `31df024b` `taken`: applied clean; reuse test red (compile) first. Reuse needs the remote presentation line inactive, so the unfolded screen line did not let it take a live remote share. No extra red lock test.
- `eef567d7` `taken`: applied clean; Teams-codec offer test red first. A share offer keeps receiving the other camera.
- `50d734f4` `taken`: applied clean; share-parameter helper missing first (compile red). Sharing again after Teams refused works.
- `8435748a` `adapted`: hand-merged because `offer_same_peer` still took peer and gathered, and `Change` had no `IceRestart`; mixer retry test uses `Camera(true)`. ScreenViewer modalities and the unfolded screen line stayed.
- `aac08478` `adapted`: hand-merged `offer_share_stop` onto the peer session; re-offer helper still remembers share mids and adopts the negotiated share; `restart_ice` is ticket 05. Resume-after-hold test red (compile) first.
- `06c766d3` `taken`: applied clean; resume test missing first. Stops requesting video when the other person stops sending on resume.
- `60906b50` `adapted`: incoming group calls keep gallery and screen lines; we still apply a pending camera background after acceptance. No upstream test.
- `650c0754` `adapted`: hold glare keeps a previously sending camera; no `IceRestart` yet. Hold-glare tests missing first.
- `ee2d6e88` `adapted`: a meeting share that cannot resume stops; mixer tests use `Camera(true)` because there is no `IceRestart`. Mixer share-stop test red (compile) first.
- `651cdfaf` `adapted`: calling router, hub and receive drop a stale screen frame after a reroute; `app-state` held-call forget is not vendored. Calling tests missing first.
- `08473cd8` `adapted`: adding someone while sharing carries the share onto our own mixer line; locales not vendored; drive loop has no `IceRestart`. Share-carry tests missing first. Carry does not pick the remote share line, so no extra red lock test.
- After every pick the ScreenViewer / ScreenSharer modality tests and the screen-line-stays-one-line test stayed green. No pick re-folded the screen line or sent Audio-only modalities.
- `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green. Integration tip stayed `e2677e553`.
