use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use xbabel_core::{ChatLine, ContextKind, ConversationKind, ConversationSummary, ProviderKind};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

pub(in crate::controller) fn hub_in_org_1_1() -> (HubController, AccountId, Rc<RefCell<Vec<String>>>)
{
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
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.refresh_live_inbox();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    (hub, org, log)
}

fn volume_log(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow()
        .iter()
        .filter(|line| line.starts_with("speaker-volume:"))
        .cloned()
        .collect()
}

fn percent(hub: &HubController) -> Option<u8> {
    hub.call_volume_view().map(|view| view.percent)
}

#[test]
fn a_connected_org_call_starts_at_full_volume_and_takes_a_new_one() {
    let (mut hub, org, log) = hub_in_org_1_1();
    assert_eq!(percent(&hub), Some(100));

    hub.set_call_volume(&org, 40).expect("volume");

    assert_eq!(volume_log(&log), ["speaker-volume:40"]);
    assert_eq!(percent(&hub), Some(40));
}

#[test]
fn volume_zero_mutes_the_speaker_and_the_toggle_brings_the_last_volume_back() {
    let (mut hub, org, log) = hub_in_org_1_1();
    hub.set_call_volume(&org, 60).expect("volume");

    hub.toggle_call_speaker(&org).expect("mute");
    assert_eq!(percent(&hub), Some(0));
    assert!(hub.call_volume_view().expect("view").muted);

    hub.toggle_call_speaker(&org).expect("unmute");
    assert_eq!(
        volume_log(&log),
        ["speaker-volume:60", "speaker-volume:0", "speaker-volume:60"]
    );
    assert!(!hub.call_volume_view().expect("view").muted);
}

#[test]
fn louder_and_quieter_stop_at_the_ends() {
    let (mut hub, org, _log) = hub_in_org_1_1();

    hub.step_call_volume(&org, true).expect("louder");
    assert_eq!(percent(&hub), Some(100));

    hub.step_call_volume(&org, false).expect("quieter");
    assert_eq!(percent(&hub), Some(90));

    hub.set_call_volume(&org, 5).expect("volume");
    hub.step_call_volume(&org, false).expect("quieter");
    assert_eq!(percent(&hub), Some(0));
}

#[test]
fn a_volume_above_full_is_full() {
    let (mut hub, org, log) = hub_in_org_1_1();

    hub.set_call_volume(&org, 200).expect("volume");

    assert_eq!(volume_log(&log), ["speaker-volume:100"]);
}

#[test]
fn the_next_call_starts_at_full_volume_again() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.set_call_volume(&org, 0).expect("volume");

    hub.hangup_call(&org).expect("hangup");
    assert_eq!(percent(&hub), None);

    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    assert_eq!(percent(&hub), Some(100));
}

#[test]
fn a_call_the_other_side_ended_forgets_its_volume() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.set_call_volume(&org, 0).expect("volume");

    hub.apply_call_event(org.clone(), xbabel_core::CallEvent::State(CallState::Ended));

    hub.apply_call_event(org, xbabel_core::CallEvent::State(CallState::Connected));
    assert_eq!(percent(&hub), Some(100));
}

#[test]
fn a_refused_volume_leaves_the_shown_one() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::failing("no engine"),
    ));

    assert!(hub.set_call_volume(&org, 10).is_err());

    assert_eq!(percent(&hub), Some(100));
}

#[test]
fn the_volume_speaks_both_interface_languages() {
    let (mut hub, _org, _log) = hub_in_org_1_1();
    let view = |hub: &HubController| {
        let view = hub.call_volume_view().expect("view");
        (view.heading, view.mute_label, view.percent_label)
    };

    hub.set_interface_language(InterfaceLanguage::German)
        .expect("german");
    assert_eq!(
        view(&hub),
        ("Lautstärke", "Lautsprecher aus", "100 %".to_owned())
    );
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    assert_eq!(view(&hub), ("Volume", "Mute speaker", "100 %".to_owned()));
}
