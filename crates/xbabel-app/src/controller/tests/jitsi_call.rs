//! Smart-Join of a Jitsi **UnifiedEvent** as a native **Call** (ticket jitsi-native-call 02).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_core::{CallCommand, CallEvent, DeviceChoice};
use xbabel_store::InMemorySecretStore;

const JITSI_URL: &str = "https://meet.jit.si/xbabel-standup";

/// The Jitsi `CallProvider` stand-in under the reserved Hub account.
struct FakeJitsiCall {
    account_id: AccountId,
    log: Rc<RefCell<Vec<String>>>,
    state: Option<CallState>,
    events: Vec<CallEvent>,
}

impl CallProvider for FakeJitsiCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        self.state
    }
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("place_call"))
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("answer"))
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("reject"))
    }
    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        self.log.borrow_mut().push(format!("join:{meeting_url}"));
        self.state = Some(CallState::Dialing);
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.log.borrow_mut().push("hangup".into());
        self.state = Some(CallState::Ended);
        Ok(())
    }
    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.log.borrow_mut().push(format!("muted:{muted}"));
        Ok(())
    }
    fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
        let label = |choice: &DeviceChoice| match choice {
            DeviceChoice::SystemDefault => "default".to_string(),
            DeviceChoice::Device(key) => key.clone(),
        };
        match command {
            CallCommand::RefreshDevices => {
                self.events
                    .push(CallEvent::Devices(xbabel_core::DeviceLists {
                        inputs: vec![xbabel_core::AudioDevice {
                            index: 1,
                            key: "usb-mic".into(),
                            name: "USB Mic".into(),
                        }],
                        outputs: vec![xbabel_core::AudioDevice {
                            index: 1,
                            key: "headset".into(),
                            name: "Headset".into(),
                        }],
                    }))
            }
            CallCommand::ListCameras => self.events.push(CallEvent::Cameras(Vec::new())),
            CallCommand::SelectInput(choice) => self
                .log
                .borrow_mut()
                .push(format!("select_input:{}", label(&choice))),
            CallCommand::SelectOutput(choice) => self
                .log
                .borrow_mut()
                .push(format!("select_output:{}", label(&choice))),
            _ => {}
        }
        Ok(())
    }
    fn drain_call_events(&mut self) -> Vec<CallEvent> {
        std::mem::take(&mut self.events)
    }
}

fn jitsi_event(url: &str) -> UnifiedEvent {
    let platform = xbabel_core::meeting_link::detect_meeting_platform(url).expect("known platform");
    UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        meeting_links: vec![MeetingLink {
            platform,
            url: url.into(),
        }],
        ..UnifiedEvent::default()
    }
}

/// The **Hub**, the fake provider's command log, and the URLs the `FakeStage` opened.
type JitsiHub = (
    HubController,
    Rc<RefCell<Vec<String>>>,
    Rc<RefCell<Vec<(AccountId, ContextKind, String)>>>,
);

/// Hub with a `FakeStage` and the fake Jitsi provider under the reserved account.
fn boot_jitsi_hub(config: HubConfig) -> JitsiHub {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        config,
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: Rc::clone(&opened),
            muted: Rc::new(RefCell::new(false)),
            closed: Rc::new(RefCell::new(0)),
        }),
    )
    .expect("boot");
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_call_provider(Box::new(FakeJitsiCall {
        account_id: jitsi_hub_account_id(),
        log: Rc::clone(&log),
        state: None,
        events: Vec::new(),
    }));
    (hub, log, opened)
}

#[test]
fn joining_a_jitsi_event_starts_a_native_call_not_a_meeting_stage() {
    let (mut hub, log, opened) = boot_jitsi_hub(HubConfig::default());
    hub.cached_events.push(jitsi_event(JITSI_URL));

    hub.join_event_meeting("standup", 11)
        .expect("Jitsi meeting joins as Call");

    assert_eq!(log.borrow().first(), Some(&format!("join:{JITSI_URL}")));
    assert!(hub.active_stage().is_none(), "must not open MeetingStage");
    assert!(opened.borrow().is_empty(), "stage must stay closed");
}

#[test]
fn meet_zoom_talk_and_bbb_links_still_open_the_meeting_stage_beside_the_jitsi_provider() {
    let urls = [
        "https://meet.google.com/abc-defg-hij",
        "https://zoom.us/j/123456789",
        "https://cloud.example.org/index.php/apps/spreed/call/room1",
        "https://bbb.example.org/rooms/abc/join",
    ];
    for url in urls {
        let (mut hub, log, opened) = boot_jitsi_hub(HubConfig::default());
        hub.cached_events.push(jitsi_event(url));

        hub.join_event_meeting("standup", 11).expect("stage join");

        assert!(hub.active_stage().is_some(), "{url} opens the MeetingStage");
        assert_eq!(opened.borrow().len(), 1, "{url} opens the stage once");
        assert!(log.borrow().is_empty(), "{url} must not reach Jitsi");
    }
}

#[test]
fn a_teams_org_link_still_joins_the_org_call_beside_the_jitsi_provider() {
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, log, opened) = boot_jitsi_hub(two_teams_config());
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams:org:1".into()),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    let mut event = jitsi_event("https://teams.microsoft.com/l/meetup-join/org-room");
    event.source_accounts = vec![AccountId("teams:org:1".into())];
    hub.cached_events.push(event);

    hub.join_event_meeting("standup", 11).expect("Org Call");

    assert_eq!(
        hub.call_banner().map(|banner| banner.account_id.0.as_str()),
        Some("teams:org:1")
    );
    assert!(opened.borrow().is_empty(), "stage must stay closed");
    assert!(log.borrow().is_empty(), "Teams must not reach Jitsi");
}

#[test]
fn the_reserved_jitsi_account_is_not_a_settings_account() {
    let (hub, _log, _opened) = boot_jitsi_hub(two_teams_config());

    let listed: Vec<AccountId> = hub
        .settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .map(|summary| summary.account_id)
        .collect();

    assert_eq!(
        listed,
        vec![
            AccountId("teams:org:1".into()),
            AccountId("teams:personal:2".into())
        ]
    );
    assert_eq!(hub.settings_account_count(), 2);
}

#[test]
fn the_onboarding_catalog_offers_no_jitsi_entry() {
    let (hub, _log, _opened) = boot_jitsi_hub(HubConfig::default());

    let titles: Vec<String> = hub
        .settings_onboarding_catalog()
        .into_iter()
        .map(|entry| entry.title.to_lowercase())
        .collect();

    assert_eq!(titles.len(), 14);
    assert!(titles.iter().all(|title| !title.contains("jitsi")));
}

#[test]
fn a_connected_jitsi_call_uses_the_saved_microphone_and_speaker_once() {
    use crate::controller::HubCallDeviceRole;

    let (mut hub, log, _opened) = boot_jitsi_hub(HubConfig::default());
    hub.set_hub_call_device(
        HubCallDeviceRole::Microphone,
        DeviceChoice::Device("usb-mic".into()),
    )
    .expect("save microphone");
    hub.set_hub_call_device(
        HubCallDeviceRole::Speaker,
        DeviceChoice::Device("headset".into()),
    )
    .expect("save speaker");
    hub.cached_events.push(jitsi_event(JITSI_URL));
    hub.join_event_meeting("standup", 11).expect("Jitsi Call");

    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::State(CallState::Connected),
    );
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::State(CallState::Connected),
    );

    let selects: Vec<String> = log
        .borrow()
        .iter()
        .filter(|line| line.starts_with("select_"))
        .cloned()
        .collect();
    assert_eq!(
        selects,
        vec![
            "select_input:usb-mic".to_string(),
            "select_output:headset".to_string()
        ]
    );
}

/// A Jitsi **Call** joined from the event and reported connected.
fn connected_jitsi_hub() -> JitsiHub {
    let (mut hub, log, opened) = boot_jitsi_hub(HubConfig::default());
    hub.cached_events.push(jitsi_event(JITSI_URL));
    hub.join_event_meeting("standup", 11).expect("Jitsi Call");
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::State(CallState::Connected),
    );
    (hub, log, opened)
}

#[test]
fn mute_and_toggle_mute_on_the_active_call_reach_the_jitsi_provider() {
    let (mut hub, log, _opened) = connected_jitsi_hub();
    let account = hub.active_call_account().cloned().expect("active Call");

    hub.mute_call(&account, true).expect("mute");
    hub.toggle_mute(&account).expect("toggle");

    let mutes: Vec<String> = log
        .borrow()
        .iter()
        .filter(|line| line.starts_with("muted:"))
        .cloned()
        .collect();
    assert_eq!(
        mutes,
        vec!["muted:true".to_string(), "muted:false".to_string()]
    );
}

#[test]
fn hanging_up_the_jitsi_call_leaves_no_live_call() {
    let (mut hub, log, _opened) = connected_jitsi_hub();
    let account = hub.active_call_account().cloned().expect("active Call");

    hub.hangup_call(&account).expect("hangup");

    assert_eq!(log.borrow().last().map(String::as_str), Some("hangup"));
    assert!(hub.active_call_account().is_none());
}

#[test]
fn a_jitsi_join_during_a_live_call_is_refused_before_the_provider() {
    let (mut hub, log, opened) = connected_jitsi_hub();
    let mut second = jitsi_event("https://meet.jit.si/xbabel-retro");
    second.id = "retro".into();
    hub.cached_events.push(second);

    let refused = hub.join_event_meeting("retro", 12);

    assert!(refused.is_err());
    let joins = log
        .borrow()
        .iter()
        .filter(|line| line.starts_with("join:"))
        .count();
    assert_eq!(joins, 1);
    assert!(opened.borrow().is_empty());
}

#[test]
fn a_connected_jitsi_call_without_tiles_opens_no_teams_window() {
    use std::time::Duration;
    use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
    use xbabel_teams::session::TeamsSessionManager;

    let (mut hub, _log, _opened) = boot_jitsi_hub(two_teams_config());
    let profiles = tempfile::tempdir().expect("profiles");
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    hub.attach_teams_runtime(TeamsSessionManager::with_runtime(
        profiles.path().to_path_buf(),
        std::sync::Arc::new(std::sync::Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn.clone()),
        Duration::ZERO,
    ));
    hub.cached_events.push(jitsi_event(JITSI_URL));
    hub.join_event_meeting("standup", 11).expect("Jitsi Call");
    let before = spawn.commands().len();

    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::State(CallState::Connected),
    );

    assert_eq!(spawn.commands().len(), before);
}

#[test]
fn a_jitsi_join_during_a_live_call_says_to_hang_up_first_in_english() {
    let (mut hub, _log, _opened) = connected_jitsi_hub();
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("English");
    let mut second = jitsi_event("https://meet.jit.si/xbabel-retro");
    second.id = "retro".into();
    hub.cached_events.push(second);

    let refused = hub.join_event_meeting("retro", 12).expect_err("refused");

    assert_eq!(
        refused.message,
        "A Call is already live. Hang up first, then join the Jitsi meeting."
    );
}
