//! Teams Personal **Call**s through the engine, and the page that has them until it runs.

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use xbabel_core::{
    CallCommand, CallEndKind, CallEvent, CallStartMedia, CallTarget, IncomingCallOffer, Participant,
};
use xbabel_teams::library_sessions::TeamsLibrarySession;

use super::super::super::teams_call_engines::EngineDesk;
use super::*;

const MIA: &str = "19:mia_me@unq.gbl.spaces";

/// Hands out the channels the test plays the engine with.
#[derive(Default)]
struct EngineBridge {
    engines: std::collections::HashMap<AccountId, LiveCallChannel>,
}

impl LiveTeamsBridge for EngineBridge {
    fn attach_session(&mut self, _spec: &TeamsSessionSpec, _port: u16) {}
    fn persist_msal_key(&mut self, _account_id: &AccountId) {}
    fn detach_session(&mut self, _account_id: &AccountId) {}
    fn take_call_channel(&mut self, account_id: &AccountId) -> Option<LiveCallChannel> {
        self.engines.remove(account_id)
    }
}

struct Personal {
    hub: HubController,
    account: AccountId,
    live: UnboundedSender<LiveTeamsEvent>,
    commands: UnboundedReceiver<CallCommand>,
    events: UnboundedSender<CallEvent>,
    _profiles: tempfile::TempDir,
}

impl Personal {
    /// What the live bridge does with an event of the engine.
    fn engine_says(&mut self, event: CallEvent) {
        self.events.send(event.clone()).expect("forwarded");
        let account_id = self.account.clone();
        self.live
            .send(LiveTeamsEvent::Call { account_id, event })
            .expect("live event");
        self.hub.pump_live_teams_events();
    }

    fn engine_attaches(&mut self) {
        let account_id = self.account.clone();
        self.live
            .send(LiveTeamsEvent::CallEngineAttached { account_id })
            .expect("live event");
        self.hub.pump_live_teams_events();
    }

    fn banner(&self) -> Option<CallState> {
        self.hub.call_banner().map(|banner| banner.state)
    }

    fn sent(&mut self) -> Vec<CallCommand> {
        std::iter::from_fn(|| self.commands.try_recv().ok()).collect()
    }
}

/// A running Personal **Account** whose page has the **Call**s, and an engine that is ready.
fn personal_with_page_calls() -> Personal {
    let mut hub = hub_with_org_and_personal();
    let profiles = attach_recording_runtime(
        &mut hub,
        RecordingProcessSpawner::with_binary("chromium-test"),
    );
    let account = personal_account_id(&hub);
    hub.note_live_session(account.clone(), 9223);
    hub.attach_personal_library_call(
        xbabel_teams::personal_call::TeamsPersonalLibraryCall::with_transport(
            account.clone(),
            xbabel_teams::personal_call::FakePersonalCallTransport::recording(Default::default()),
        ),
    );
    hub.cached_conversations
        .push(xbabel_core::ConversationSummary {
            id: MIA.into(),
            account_id: account.clone(),
            context: ContextKind::Personal,
            kind: xbabel_core::ConversationKind::Direct,
            title: "Mia".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: Some("8:live:mia".into()),
        });
    let (command_sender, commands) = unbounded_channel();
    let (events, event_receiver) = unbounded_channel();
    let mut bridge = EngineBridge::default();
    bridge
        .engines
        .insert(account.clone(), (command_sender, event_receiver));
    let (live, received) = unbounded_channel();
    hub.attach_live_teams_bridge(Box::new(bridge), received);
    Personal {
        hub,
        account,
        live,
        commands,
        events,
        _profiles: profiles,
    }
}

fn mia_rings(ring_id: u64) -> IncomingCallOffer {
    IncomingCallOffer {
        ring_id,
        caller: Participant {
            id: "8:live:mia".into(),
            display_name: "Mia".into(),
            email: None,
        },
        conversation_id: Some(MIA.into()),
        video: false,
        is_group: false,
        subject: None,
    }
}

#[test]
fn a_personal_call_is_placed_and_steered_through_the_engine() {
    let mut personal = personal_with_page_calls();
    personal.engine_attaches();
    let account = personal.account.clone();

    personal.hub.place_call(MIA).expect("the engine places it");
    assert!(matches!(
        personal.sent().as_slice(),
        [CallCommand::Dial {
            target: CallTarget::People { conversation_id, callees },
            media: CallStartMedia::Audio,
        }] if conversation_id == MIA && callees[0].id == "8:live:mia"
    ));
    personal.engine_says(CallEvent::State(CallState::Connected));
    assert_eq!(personal.banner(), Some(CallState::Connected));
    personal.sent();

    personal.hub.mute_call(&account, true).expect("mute");
    personal
        .hub
        .set_call_camera(&account, true)
        .expect("camera");
    personal
        .hub
        .refresh_call_share_sources(&account)
        .expect("share");
    personal.hub.hangup_call(&account).expect("hang up");
    let sent = personal.sent();
    for expected in [
        CallCommand::SetMuted(true),
        CallCommand::SetCamera(true),
        CallCommand::RefreshShareSources,
        CallCommand::Hangup,
    ] {
        assert!(sent.contains(&expected), "{expected:?} missing in {sent:?}");
    }
}

#[test]
fn a_personal_ring_is_answered_or_declined_at_the_engine() {
    let mut personal = personal_with_page_calls();
    personal.engine_attaches();
    let account = personal.account.clone();

    personal.engine_says(CallEvent::IncomingRing(mia_rings(4)));
    assert_eq!(personal.banner(), Some(CallState::RingingIncoming));
    personal.hub.reject_call(&account).expect("decline");
    assert_eq!(personal.sent(), [CallCommand::Decline { ring_id: 4 }]);

    personal.engine_says(CallEvent::IncomingRing(mia_rings(5)));
    personal.hub.answer_call(&account).expect("answer");
    assert!(personal.sent().contains(&CallCommand::Answer {
        ring_id: 5,
        media: CallStartMedia::Audio,
    }));
}

#[test]
fn a_ring_the_page_shows_is_not_shown_again_by_the_engine() {
    let mut personal = personal_with_page_calls();
    let account = personal.account.clone();
    personal
        .hub
        .receive_incoming_call_offer(&account, mia_rings(1), 10);
    personal.engine_attaches();
    personal.engine_says(CallEvent::IncomingRing(mia_rings(7)));
    assert_eq!(
        personal
            .hub
            .incoming_offer
            .as_ref()
            .map(|(_, offer)| offer.ring_id),
        Some(1),
        "the ring of the page stays"
    );

    personal.engine_says(CallEvent::RingEnded {
        ring_id: 7,
        kind: CallEndKind::Other,
        answered_by: None,
    });
    personal
        .hub
        .reject_call(&account)
        .expect("decline on the page");
    assert!(personal.sent().is_empty(), "the page declines its own ring");

    personal.hub.pump_live_teams_events();
    personal
        .hub
        .place_call(MIA)
        .expect("the engine has the Calls now");
    assert!(matches!(personal.sent()[..], [CallCommand::Dial { .. }]));
}

#[tokio::test]
async fn an_engine_that_does_not_start_is_tried_again_and_the_page_keeps_the_calls() {
    let mut personal = personal_with_page_calls();
    let tries = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = Arc::clone(&tries);
    let starter: CallEngineStarter = Arc::new(move |_session| {
        counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Box::pin(async { Err(ProviderError::new("no endpoint")) })
    });
    let session = TeamsLibrarySession::connect_personal_with_transport(
        personal.account.clone(),
        Arc::new(UngrantedOrgTransport),
    )
    .await
    .expect("session");
    let desk = EngineDesk {
        account_id: personal.account.clone(),
        sender: personal.live.clone(),
        channels: Arc::default(),
    };
    desk.start_personal(&starter, session, &[Duration::ZERO; 2])
        .await;

    assert_eq!(tries.load(std::sync::atomic::Ordering::SeqCst), 3);
    assert_eq!(
        personal.hub.pump_live_teams_events(),
        0,
        "no error reaches the Hub"
    );
    personal.hub.place_call(MIA).expect("the page places it");
    assert_eq!(personal.banner(), Some(CallState::Dialing));
    assert!(personal.sent().is_empty());
}
