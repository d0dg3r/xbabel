# 06: Mute of a Personal Call presses the page's mic button

**What to build:** Follow-up of ticket 04 (open note). Since ticket 04 every Personal 1:1 **Call** lives on the windowless Personal page: place presses the page's «Audio call», answer its Accept, hang-up and reject press its Leave or Decline. The `updateEndpointState` links went with the Rust invitation, so **Stumm** on a Personal **Call** now returns the CallSignalling gate error and the microphone stays open. Mute moves to the page the same way: **Stumm** presses the page's own mic button, and **Stumm aufheben** presses it back.

Live page labels during a placed **Call** on 2026-12-10: `Leave`, `Mute mic`, `Turn camera on`. The idle chat showed «Unmuted» as text, not as a button. The label while muted is not captured yet. Teams web normally shows `Unmute mic`; this ticket uses `Unmute mic` as the muted label, and the manual check confirms or corrects it.

Rules for the page script:

- Mute presses `button[aria-label="Mute mic"]`, unmute presses `button[aria-label="Unmute mic"]`.
- It is idempotent: if the page already shows the label of the wanted state (`Unmute mic` when muting, `Mute mic` when unmuting), it presses nothing and succeeds.
- If the page shows neither label, it fails with a plain error and the **Hub** shows it.
- It looks once and clicks at most once. It reads and clicks DOM only (no cookies, tokens or storage).

**Blocked by:** 04

**Touches:** `crates/xbabel-teams/src/personal_call.rs`, `crates/xbabel-teams/src/personal_call/page_mic.rs`, `crates/xbabel-teams/tests/personal_page_mute.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/controller/chats/tests/personal_call_rings.rs`

**Status:** ready-for-agent

- [ ] Provider: `set_muted(true)` on a Personal **Call** on the page runs a page script that presses `Mute mic`; `set_muted(false)` presses `Unmute mic`. The script reads and clicks DOM only.
- [ ] Provider: muting when the page already shows `Unmute mic` presses nothing and succeeds (and the same for unmuting when the page shows `Mute mic`).
- [ ] Provider: a page that shows no mic control fails `set_muted` with a plain error.
- [ ] Hub: muting a Personal **Call** through `HubController` reaches the Personal transport (the page mic press), and the **Call** surface shows muted (**Stumm aufheben**).
- [ ] Hub: a failed page press leaves the **Call** unmuted on the **Call** surface and shows the **Provider** error in the **Hub**.
- [ ] **Manual:** During a Personal **Call** with the phone account, a person presses **Stumm** in xbabel: the phone side stops hearing them. **Stumm aufheben**: the phone side hears them again. The **Hub** mute state matches each time, and the label the page shows while muted is noted under `## Comments`.

## Comments
