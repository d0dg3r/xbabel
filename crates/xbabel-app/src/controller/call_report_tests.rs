use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use xbabel_core::{
    CallAudioSample, CallEvent, CallReport, ChatLine, ContextKind, ConversationKind,
    ConversationSummary, ProviderKind,
};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

fn hub_in_org_meeting() -> (HubController, AccountId) {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.join_meeting_link("https://teams.microsoft.com/l/meetup-join/org-room", 11)
        .expect("meeting");
    (hub, org)
}

fn hub_in_org_1_1() -> (HubController, AccountId) {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "hi")],
            1000,
        ),
    );
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.refresh_live_inbox();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    (hub, org)
}

fn opus_sample() -> CallAudioSample {
    CallAudioSample {
        codec: "opus".into(),
        bytes: 8_000,
        loss: 3,
        concealed_samples: 12,
        collected_ms: 2_000,
    }
}

#[test]
fn hangup_after_audio_samples_yields_a_call_report() {
    let (mut hub, org) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::AudioSample(opus_sample()));

    hub.hangup_call(&org).expect("hangup");

    assert_eq!(
        hub.call_report(),
        Some(CallReport {
            codec: "opus".into(),
            bitrate_bps: 32_000,
            loss: 3,
            dropouts: 12,
        })
    );
}

#[test]
fn hangup_without_audio_samples_yields_no_call_report() {
    let (mut hub, org) = hub_in_org_meeting();

    hub.hangup_call(&org).expect("hangup");

    assert_eq!(hub.call_report(), None);
}

#[test]
fn closing_the_call_report_clears_the_card() {
    let (mut hub, org) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::AudioSample(opus_sample()));
    hub.hangup_call(&org).expect("hangup");
    assert!(hub.call_report().is_some());

    hub.close_call_report();

    assert_eq!(hub.call_report(), None);
}

#[test]
fn the_next_call_clears_the_call_report() {
    let (mut hub, org) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::AudioSample(opus_sample()));
    hub.hangup_call(&org).expect("hangup");
    assert!(hub.call_report().is_some());

    hub.join_meeting_link("https://teams.microsoft.com/l/meetup-join/org-room", 12)
        .expect("next meeting");

    assert_eq!(hub.call_report(), None);
}

#[test]
fn a_call_report_is_not_written_to_call_history() {
    let (mut hub, org) = hub_in_org_1_1();
    hub.apply_call_event(org.clone(), CallEvent::AudioSample(opus_sample()));
    hub.hangup_call(&org).expect("hangup");

    let rows = hub.call_history();
    let dump = format!("{rows:?}");
    assert!(!dump.contains("opus"), "{dump}");
    assert!(!dump.contains("32000"), "{dump}");
    assert!(!dump.contains("CallReport"), "{dump}");
}

#[test]
fn a_call_report_is_not_written_to_sqlite() {
    let (mut hub, org) = hub_in_org_1_1();
    hub.apply_call_event(org.clone(), CallEvent::AudioSample(opus_sample()));
    hub.hangup_call(&org).expect("hangup");

    let stored = hub.store.list_call_history().expect("history");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].counterpart, "Ada");
    let dump = format!("{stored:?}");
    assert!(!dump.contains("opus"), "{dump}");
    assert!(!dump.contains("32000"), "{dump}");
    assert!(!dump.contains("CallReport"), "{dump}");
}

#[test]
fn call_health_stays_the_live_indicator_during_the_call() {
    use xbabel_core::{CallHealth, CallHealthLimitation, NetworkLevel};

    let (mut hub, org) = hub_in_org_meeting();
    hub.apply_call_event(
        org.clone(),
        CallEvent::Health(CallHealth {
            level: NetworkLevel::Poor,
            round_trip_ms: 420,
            packet_loss_tenths_percent: 65,
            jitter_ms: 34,
            cpu_limited: false,
            limitation: CallHealthLimitation::Bandwidth,
            ..CallHealth::default()
        }),
    );
    hub.apply_call_event(org, CallEvent::AudioSample(opus_sample()));

    assert!(hub.call_health_indicator().is_some());
    assert_eq!(hub.call_report(), None);
}

#[test]
fn a_teams_personal_call_yields_no_teams_org_call_report() {
    let personal = AccountId("teams-personal".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: personal.clone(),
            display_name: "Privat".into(),
            provider: ProviderKind::TeamsPersonal,
            context: ContextKind::Personal,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_personal_library_call(xbabel_teams::personal_call::TeamsPersonalLibraryCall::new(
        personal.clone(),
    ));
    hub.apply_reported_call(personal.clone(), Some(xbabel_core::CallState::Connected));
    hub.apply_call_event(personal.clone(), CallEvent::AudioSample(opus_sample()));

    let _ = hub.hangup_call(&personal);

    assert_eq!(hub.call_report(), None);
}

#[test]
fn a_jitsi_call_yields_no_teams_org_call_report() {
    struct FakeJitsiCall {
        account_id: AccountId,
    }
    impl xbabel_core::CallProvider for FakeJitsiCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<xbabel_core::CallState> {
            Some(xbabel_core::CallState::Connected)
        }
        fn place_call(&mut self, _conversation_id: &str) -> Result<(), xbabel_core::ProviderError> {
            Err(xbabel_core::ProviderError::unsupported("place_call"))
        }
        fn answer(&mut self) -> Result<(), xbabel_core::ProviderError> {
            Err(xbabel_core::ProviderError::unsupported("answer"))
        }
        fn reject(&mut self) -> Result<(), xbabel_core::ProviderError> {
            Err(xbabel_core::ProviderError::unsupported("reject"))
        }
        fn hangup(&mut self) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account_id = super::jitsi_meeting::jitsi_hub_account_id();
    hub.attach_call_provider(Box::new(FakeJitsiCall {
        account_id: account_id.clone(),
    }));
    hub.apply_reported_call(account_id.clone(), Some(xbabel_core::CallState::Connected));
    hub.apply_call_event(account_id.clone(), CallEvent::AudioSample(opus_sample()));

    hub.hangup_call(&account_id).expect("hangup");

    assert_eq!(hub.call_report(), None);
}

#[test]
fn a_sip_call_yields_no_teams_org_call_report() {
    use xbabel_core::SipTransport;
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let endpoint_id = hub
        .add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");
    let account_id = hub
        .config
        .sip_endpoints
        .iter()
        .find(|endpoint| endpoint.id == endpoint_id)
        .map(|endpoint| endpoint.account_id.clone())
        .expect("sip account");
    hub.apply_call_event(account_id.clone(), CallEvent::AudioSample(opus_sample()));

    hub.hangup_call(&account_id).expect("hangup");

    assert_eq!(hub.call_report(), None);
}

#[test]
fn an_ended_org_call_with_samples_yields_a_call_report() {
    let (mut hub, org) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::AudioSample(opus_sample()));

    hub.apply_call_event(org, CallEvent::State(xbabel_core::CallState::Ended));

    assert_eq!(
        hub.call_report().map(|report| report.codec),
        Some("opus".into())
    );
}

#[test]
fn calls_draws_the_call_report_card_from_the_controller() {
    let calls = include_str!("../ui_calendar/calls.rs");
    assert!(calls.contains("call_report_view()"));
    assert!(calls.contains("close_call_report()"));
}

#[test]
fn the_call_report_card_speaks_german() {
    let (mut hub, org) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::AudioSample(opus_sample()));
    hub.hangup_call(&org).expect("hangup");

    let view = hub.call_report_view().expect("card");
    assert_eq!(view.title, "Anrufbericht");
    assert_eq!(view.close_label, "Schliessen");
    assert_eq!(view.loss_label, "Verlust");
    assert_eq!(view.dropouts_label, "Aussetzer");
}

#[test]
fn the_call_report_card_speaks_english_when_the_interface_does() {
    let (mut hub, org) = hub_in_org_meeting();
    hub.interface_language = xbabel_core::InterfaceLanguage::English;
    hub.apply_call_event(org.clone(), CallEvent::AudioSample(opus_sample()));
    hub.hangup_call(&org).expect("hangup");

    let view = hub.call_report_view().expect("card");
    assert_eq!(view.title, "Call report");
    assert_eq!(view.close_label, "Close");
    assert_eq!(view.loss_label, "Loss");
    assert_eq!(view.dropouts_label, "Dropouts");
}
