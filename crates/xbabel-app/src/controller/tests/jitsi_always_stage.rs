//! «Jitsi immer im Meeting-Fenster öffnen» skips the native Jitsi **Call** path
//! (ticket jitsi-native-call 06).

use super::jitsi_pasted_link::pasting_with;
use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_store::InMemorySecretStore;

const JITSI_URL: &str = "https://meet.jit.si/xbabel-standup";

fn always_stage() -> HubConfig {
    HubConfig {
        jitsi_always_meeting_stage: true,
        ..HubConfig::default()
    }
}

fn jitsi_event() -> UnifiedEvent {
    UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: JITSI_URL.into(),
        }],
        ..UnifiedEvent::default()
    }
}

#[test]
fn the_always_meeting_stage_setting_is_saved_to_the_config_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let config_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        HubConfig::default(),
        Some(config_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: Rc::new(RefCell::new(Vec::new())),
            muted: Rc::new(RefCell::new(false)),
            closed: Rc::new(RefCell::new(0)),
        }),
    )
    .expect("boot");
    assert!(!hub.hub_jitsi_always_meeting_stage());

    hub.set_hub_jitsi_always_meeting_stage(true)
        .expect("save setting");

    assert!(hub.hub_jitsi_always_meeting_stage());
    let saved = xbabel_store::load_config(&config_path).expect("reload");
    assert!(saved.jitsi_always_meeting_stage);
}

#[test]
fn with_the_setting_on_smart_join_opens_a_jitsi_event_in_the_meeting_stage() {
    let mut p = pasting_with(always_stage());
    p.hub.cached_events.push(jitsi_event());

    p.hub.join_event_meeting("standup", 11).expect("stage join");

    assert!(p.joins.borrow().is_empty(), "Jitsi provider untouched");
    let urls: Vec<String> = p
        .opened
        .borrow()
        .iter()
        .map(|(_, _, url)| url.clone())
        .collect();
    assert_eq!(urls, [JITSI_URL.to_string()]);
    assert!(p.hub.active_call_account().is_none());
}

#[test]
fn with_the_setting_on_a_pasted_self_hosted_link_opens_the_meeting_stage() {
    let url = "https://meet.example.org/xbabel-standup";
    let mut p = pasting_with(always_stage());

    p.hub.join_meeting_link(url, 11).expect("stage join");

    assert!(p.joins.borrow().is_empty(), "Jitsi provider untouched");
    let urls: Vec<String> = p
        .opened
        .borrow()
        .iter()
        .map(|(_, _, url)| url.clone())
        .collect();
    assert_eq!(urls, [url.to_string()]);
    assert!(p.hub.active_stage().is_some());
}

#[test]
fn turning_the_setting_off_again_joins_a_jitsi_event_natively() {
    let mut p = pasting_with(always_stage());
    p.hub.cached_events.push(jitsi_event());
    p.hub
        .set_hub_jitsi_always_meeting_stage(false)
        .expect("turn off");

    p.hub
        .join_event_meeting("standup", 11)
        .expect("native join");

    assert_eq!(p.joins.borrow().as_slice(), [JITSI_URL.to_string()]);
    assert!(p.opened.borrow().is_empty(), "no MeetingStage");
}

#[test]
fn the_devices_page_offers_the_setting_with_german_and_english_labels() {
    let mut p = pasting_with(HubConfig::default());
    let fields = p.hub.settings_fields(SettingsArea::Devices);
    assert!(fields.contains(&SettingsField::JitsiAlwaysMeetingStage));

    p.hub.resolve_interface_language("de");
    assert_eq!(
        p.hub
            .settings_field_label(SettingsField::JitsiAlwaysMeetingStage),
        "Jitsi immer im Meeting-Fenster öffnen"
    );
    p.hub.resolve_interface_language("en");
    assert_eq!(
        p.hub
            .settings_field_label(SettingsField::JitsiAlwaysMeetingStage),
        "Always open Jitsi in the meeting window"
    );
}
