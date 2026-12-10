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

**Status:** done

- [x] Provider: `set_muted(true)` on a Personal **Call** on the page runs a page script that presses `Mute mic`; `set_muted(false)` presses `Unmute mic`. The script reads and clicks DOM only.
- [x] Provider: muting when the page already shows `Unmute mic` presses nothing and succeeds (and the same for unmuting when the page shows `Mute mic`).
- [x] Provider: a page that shows no mic control fails `set_muted` with a plain error.
- [x] Hub: muting a Personal **Call** through `HubController` reaches the Personal transport (the page mic press), and the **Call** surface shows muted (**Stumm aufheben**).
- [x] Hub: a failed page press leaves the **Call** unmuted on the **Call** surface and shows the **Provider** error in the **Hub**.
- [x] **Manual:** During a Personal **Call** with the phone account, a person presses **Stumm** in xbabel: the phone side stops hearing them. **Stumm aufheben**: the phone side hears them again. The **Hub** mute state matches each time, and the label the page shows while muted is noted under `## Comments`.

## Comments

- 2026-12-10 (agent, `fix/personal-mute`): Implemented. `LivePersonalCallTransport::set_muted` asks the page (`PersonalPageExchange::press_mic`); on the live page that runs `PERSONAL_PRESS_MIC_JS` (`personal_call/page_mic.rs`) with `press` and `shown`. The script returns `already` when the page shows `shown` (the wanted state), presses `press` otherwise, and reports no control when neither shows: «Personal page shows no mic control for this Call». One look, at most one click, no waits; DOM only. Rust posts no `updateEndpointState`. `HubController::mute_call` now sets the **Hub** error when the **Provider** refuses, and keeps the old mute state (this also applies to an Org **Call**).
  - Red before green (Provider, `crates/xbabel-teams/tests/personal_page_mute.rs`): `muting_a_call_on_the_page_presses_its_mute_mic_button` (panicked at `expect`: `set_muted` still returned the CallSignalling gate); `muting_a_page_that_already_shows_unmute_mic_presses_nothing` (panicked: the script got no `shown` label); `a_page_without_a_mic_control_fails_the_mute_with_a_plain_error` (panicked at `expect_err`: the mute returned Ok). `unmuting_a_call_on_the_page_presses_its_unmute_mic_button` was green on its first run, because the first cycle already chose the label by state; checked that it bites: with `Mute mic` for both states it fails.
  - Red before green (**Hub**, `controller::chats::tests::personal_call_rings`): `muting_a_personal_call_presses_the_page_mic_and_the_call_surface_shows_muted` was written after the **Provider** slice; with the transport's `set_muted` taken out it fails (left `None`, right `Some(true)`: Stumm hit the gate), with it back it passes. `a_personal_mute_the_page_cannot_press_stays_unmuted_and_shows_the_error` (left `None`, right `Some("Personal page shows no mic control for this Call")`: `mute_call` did not show the error).
  - Open: the muted label `Unmute mic` is the Teams web one and not seen on the Personal page yet. If the manual check shows another label, `UNMUTE_MIC` in `page_mic.rs` changes. Mute state is not read back from the page: a mute pressed on the page itself (not in xbabel) does not reach the **Hub**.
- 2026-12-10 (manual check, Personal account `teams:personal:4` with the phone account): a Call placed from xbabel, answered on the phone. **Stumm** in xbabel: the phone side no longer heard the person. **Stumm aufheben**: the phone side heard them again. The **Hub** mute state matched each time. Muted label: `Unmute mic`. The unmute pressed it without the «no mic control» error, so the page showed `Unmute mic` while muted; `UNMUTE_MIC` stays.
