//! Teams Personal tones (call-tones ticket 04). The Teams Personal page plays its own
//! **Ringtone** for an incoming **Call** (live 2026-12-09), so the **Hub** stays quiet there.
//! An outgoing Personal **Call** is placed from Rust and the page plays nothing (live
//! 2026-12-10), so the **Hub** plays the ringback.

use super::*;
use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

/// A Hub with one Teams Personal **Account**, the listening computer, and `provider` attached.
fn listening_personal_hub(
    provider: impl FnOnce(AccountId) -> TeamsPersonalLibraryCall<FakePersonalCallTransport>,
) -> (HubController, AccountId, Rc<RefCell<Vec<Heard>>>) {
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
    hub.attach_personal_library_call(provider(personal.clone()));
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.install_computer_call_devices(Box::new(ListeningComputer {
        log: Rc::clone(&log),
    }));
    (hub, personal, log)
}

#[test]
fn a_ringing_incoming_teams_personal_call_asks_for_no_sound() {
    let (mut hub, _personal, log) = listening_personal_hub(|personal| {
        let mut provider = TeamsPersonalLibraryCall::with_transport(
            personal,
            FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        );
        provider.ring_incoming(xbabel_core::IncomingCallOffer {
            ring_id: 1,
            caller: xbabel_core::Participant {
                id: "8:live:ada".into(),
                display_name: "Ada".into(),
                email: None,
            },
            conversation_id: None,
            video: false,
            is_group: false,
            subject: None,
        });
        provider
    });
    assert!(hub.hub_notification_sound());
    hub.poll_calls(10);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );
    assert!(log.borrow().is_empty());
}

const MIA: &str = "19:me-personal_mia-personal@unq.gbl.spaces";

/// A Teams Personal Hub that can place a 1:1 **Call** to Mia on a live Session.
struct PlacingPersonal {
    hub: HubController,
    personal: AccountId,
    log: Rc<RefCell<Vec<Heard>>>,
    /// Stands for the remote side answering.
    answered: Rc<std::cell::Cell<bool>>,
}

fn placing_personal_hub() -> PlacingPersonal {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let mut answered = None;
    let (mut hub, personal, log) = listening_personal_hub(|personal| {
        let transport = FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new())));
        answered = Some(transport.remote_answered());
        TeamsPersonalLibraryCall::with_transport(personal, transport)
    });
    hub.note_live_session(personal.clone(), 9223);
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![ConversationSummary {
                id: MIA.into(),
                account_id: personal.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Mia Keller".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_my_user_id("me-personal"),
    );
    hub.refresh_live_inbox();
    PlacingPersonal {
        hub,
        personal,
        log,
        answered: answered.expect("transport"),
    }
}

/// The Personal **Provider** hands the **Hub** every event it queued, as one tick would.
fn personal_reports(hub: &mut HubController, personal: &AccountId) {
    let events = hub
        .call_providers
        .iter_mut()
        .find(|provider| provider.account_id() == personal)
        .expect("Personal provider")
        .drain_call_events();
    for event in events {
        hub.apply_call_event(personal.clone(), event);
    }
}

#[test]
fn a_ringing_outgoing_teams_personal_call_asks_for_the_ringback_on_the_saved_speaker() {
    let PlacingPersonal {
        mut hub,
        personal,
        log,
        ..
    } = placing_personal_hub();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    hub.place_call(MIA)
        .expect("Anrufen places the Personal Call");
    personal_reports(&mut hub, &personal);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert_eq!(
        log.borrow().last(),
        Some(&Heard::Play(
            CallSound::Ringback,
            DeviceChoice::Device("spk-usb".into())
        )),
        "the page plays no ringback for a Call placed from Rust, so the Hub must"
    );
}

#[test]
fn a_connected_teams_personal_call_that_ends_asks_for_the_end_tone_on_the_saved_speaker() {
    let PlacingPersonal {
        mut hub,
        personal,
        log,
        answered,
    } = placing_personal_hub();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    hub.place_call(MIA)
        .expect("Anrufen places the Personal Call");
    personal_reports(&mut hub, &personal);
    answered.set(true);
    hub.follow_call_state();
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    hub.hangup_call(&personal)
        .expect("Auflegen ends the Personal Call");
    assert_eq!(
        log.borrow().last(),
        Some(&Heard::Play(
            CallSound::EndTone,
            DeviceChoice::Device("spk-usb".into())
        ))
    );
}
