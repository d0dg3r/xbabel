# 02: Smart-Join starts a native Jitsi Call

**What to build:** «Beitreten» on a **UnifiedEvent** with a Jitsi link starts a native **Call** in the cockpit instead of the **MeetingStage**. The **Hub** registers the Jitsi `CallProvider` at boot under a reserved, Hub-owned `AccountId`, which does not appear in **Settings** or in the **Account** list, and hands it the app's Tokio runtime handle. The **Call** uses the saved microphone and speaker (ADR-0029), and mute, toggle-mute and hang-up from the cockpit, hotkey and tray work as for any **Call**. The one-live-**Call** rule applies. Every non-Jitsi link and the Teams Org path behave as before.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/stage.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/startup.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/Cargo.toml`, `crates/xbabel-jitsi/`

**Status:** done

- [x] **Hub**: `join_event_meeting` on an event whose first link is Jitsi calls `join_meeting` on the Jitsi `CallProvider` under the reserved account and leaves the **MeetingStage** inactive. Tested headless with a fake Jitsi provider and `FakeStage` (prior art: `joining_work_teams_meeting_opens_org_call_not_meeting_stage`).
- [x] **Hub**: a Teams Org link still goes to the Org **Call**, and Meet, Zoom, Nextcloud Talk and BBB links still open the **MeetingStage**, unchanged.
- [x] **Hub**: the reserved Jitsi account is not listed by the **Settings** account list or the onboarding catalog.
- [x] **Hub**: after the provider reports the **Call** connected, the saved microphone and speaker are applied once through `apply_saved_hub_call_devices_once`.
- [x] **Hub**: `mute_call`, `toggle_mute` and `hangup_call` reach the Jitsi provider; hang-up leaves no live **Call**. A Jitsi join during a live **Call** follows the same rule as a Teams Org meeting join.
- [x] `main.rs` registers the Jitsi provider at boot with the existing Tokio runtime handle. Shell test: the provider is attached after boot.

## Comments

- Review fix: the Provider answers `CallCommand::RefreshDevices` with `CallEvent::Devices` from the platform list through the `CallAudioDevices` port (`refresh_devices_reports_the_platform_input_and_output_lists`). `SetMicSettings` goes through the same port to `calling::noise_stage::apply_for_outgoing`, the capture hook Teams arms, and is reported back as `CallEvent::MicSettings` (`set_mic_settings_switches_the_microphone_processing`, `set_mic_settings_reports_the_applied_settings`). Note: Teams swaps to a classical-NS device track for «Low»; the Jitsi meeting keeps its one outgoing track, so «Low» arms no suppression there.
- Review fix: `finish_connected_call` no longer asks for a Teams client window when the connected **Call** is the Jitsi one, even with no tiles yet (`a_connected_jitsi_call_without_tiles_opens_no_teams_window`). That test was already green before the guard: `relaunch_teams` finds no Teams spec for the reserved account and fails quietly. The guard makes the rule explicit instead of resting on that failure.
- Review fix: a native Jitsi join refused during a live **Call** now says so in the active **InterfaceLanguage** from the catalog (`jitsi_join_during_live_call_message` in `copy_jitsi.rs`) instead of the copied MeetingStage sentence (`a_jitsi_join_during_a_live_call_says_to_hang_up_first_in_english`). The reserved account's name comes from `jitsi_account_name` (`the_meeting_chat_row_names_the_jitsi_account_in_english`, green before the move: the brand reads the same in both languages).
