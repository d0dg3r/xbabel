//! The meeting's **Participant**s on a Jitsi **Call**: rows with mute, camera and the dominant
//! speaker, following the Provider's events (ticket jitsi-native-call 07).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_core::{
    CallEvent, CallMediaSurface, CallParticipantMarks, CallParticipantState, CallTile, Participant,
};
use xbabel_store::InMemorySecretStore;

const JITSI_URL: &str = "https://meet.jit.si/xbabel-standup";

/// The Jitsi `CallProvider` stand-in: joins, and reports nothing by itself.
struct FakeJitsiCall {
    account_id: AccountId,
    state: Option<CallState>,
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
    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        self.state = Some(CallState::Dialing);
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        Ok(())
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// A Hub whose Jitsi **Call** joined from a **UnifiedEvent** and is connected.
pub(in crate::controller) fn connected_jitsi_call() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: Rc::new(RefCell::new(Vec::new())),
            muted: Rc::new(RefCell::new(false)),
            closed: Rc::new(RefCell::new(0)),
        }),
    )
    .expect("boot");
    hub.attach_call_provider(Box::new(FakeJitsiCall {
        account_id: jitsi_hub_account_id(),
        state: None,
    }));
    hub.cached_events.push(UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: JITSI_URL.into(),
        }],
        ..UnifiedEvent::default()
    });
    hub.join_event_meeting("standup", 11).expect("Jitsi Call");
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::State(CallState::Connected),
    );
    hub
}

/// The Provider reports these **Participant**s as tiles, in this order.
pub(in crate::controller) fn report_tiles(hub: &mut HubController, people: &[(&str, &str)]) {
    let tiles = people
        .iter()
        .map(|(id, name)| CallTile {
            participant: Participant {
                id: (*id).into(),
                display_name: (*name).into(),
                email: None,
            },
        })
        .collect();
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::Media(CallMediaSurface {
            tiles,
            shared_screen: None,
        }),
    );
}

fn state(id: &str, muted: bool, camera: bool) -> CallParticipantState {
    CallParticipantState {
        participant_id: id.into(),
        muted,
        camera,
    }
}

#[test]
fn a_jitsi_call_lists_each_participant_with_mute_and_camera_state() {
    let mut hub = connected_jitsi_call();
    report_tiles(&mut hub, &[("b7c41d02", "Browser"), ("c9d8e7f6", "Grace")]);

    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::ParticipantMarks(CallParticipantMarks {
            states: vec![
                state("b7c41d02", true, false),
                state("c9d8e7f6", false, true),
            ],
            dominant_speaker: None,
        }),
    );

    let rows: Vec<(String, Option<bool>, Option<bool>)> = hub
        .active_call_participant_rows()
        .into_iter()
        .map(|row| (row.participant.display_name, row.muted, row.camera))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("Browser".to_string(), Some(true), Some(false)),
            ("Grace".to_string(), Some(false), Some(true)),
        ]
    );
}

#[test]
fn the_dominant_speaker_the_provider_reports_is_marked_on_its_row() {
    let mut hub = connected_jitsi_call();
    report_tiles(&mut hub, &[("b7c41d02", "Browser"), ("c9d8e7f6", "Grace")]);

    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::ParticipantMarks(CallParticipantMarks {
            states: Vec::new(),
            dominant_speaker: Some("c9d8e7f6".into()),
        }),
    );

    let dominant: Vec<String> = hub
        .active_call_participant_rows()
        .into_iter()
        .filter(|row| row.dominant_speaker)
        .map(|row| row.participant.display_name)
        .collect();
    assert_eq!(dominant, vec!["Grace".to_string()]);
}

#[test]
fn a_participant_who_joins_or_leaves_updates_the_rows() {
    let mut hub = connected_jitsi_call();
    report_tiles(&mut hub, &[("b7c41d02", "Browser")]);
    report_tiles(&mut hub, &[("b7c41d02", "Browser"), ("c9d8e7f6", "Grace")]);

    report_tiles(&mut hub, &[("c9d8e7f6", "Grace")]);

    let names: Vec<String> = hub
        .active_call_participant_rows()
        .into_iter()
        .map(|row| row.participant.display_name)
        .collect();
    assert_eq!(names, vec!["Grace".to_string()]);
}

/// A Teams Org **Call** to Ada whose Provider shows Ada's tile and reports no markers.
fn teams_call_with_ada_tile() -> HubController {
    use xbabel_core::{ConversationKind, SessionHealth};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(two_teams_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.attach_org_library_call(
        TeamsOrgLibraryCall::connected(
            AccountId("teams:org:1".into()),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        )
        .with_media_fixture(
            vec![CallTile {
                participant: Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                },
            }],
            None,
        ),
    );
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("place");
    hub
}

#[test]
fn a_teams_call_shows_no_dominant_speaker_and_keeps_its_participant_rows() {
    let hub = teams_call_with_ada_tile();

    let rows = hub.active_call_participant_rows();

    let participants: Vec<Participant> = rows.iter().map(|r| r.participant.clone()).collect();
    assert_eq!(participants, hub.active_call_participants());
    assert_eq!(
        rows.iter()
            .map(|r| (
                r.participant.id.as_str(),
                r.muted,
                r.camera,
                r.dominant_speaker
            ))
            .collect::<Vec<_>>(),
        vec![("ada", None, None, false)]
    );
}

#[test]
fn markers_a_finished_jitsi_call_reported_do_not_reach_the_next_teams_call() {
    let mut hub = teams_call_with_ada_tile();
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::ParticipantMarks(CallParticipantMarks {
            states: vec![state("ada", true, true)],
            dominant_speaker: Some("ada".into()),
        }),
    );

    let row = hub.active_call_participant_rows().remove(0);

    assert_eq!((row.muted, row.dominant_speaker), (None, false));
}

#[test]
fn the_next_jitsi_call_starts_without_the_last_calls_markers() {
    let mut hub = connected_jitsi_call();
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::ParticipantMarks(CallParticipantMarks {
            states: vec![state("b7c41d02", true, true)],
            dominant_speaker: Some("b7c41d02".into()),
        }),
    );
    hub.apply_call_event(jitsi_hub_account_id(), CallEvent::State(CallState::Ended));
    hub.join_event_meeting("standup", 12)
        .expect("second Jitsi Call");
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::State(CallState::Connected),
    );

    report_tiles(&mut hub, &[("b7c41d02", "Browser")]);

    let row = hub.active_call_participant_rows().remove(0);
    assert_eq!((row.muted, row.dominant_speaker), (None, false));
}

#[test]
fn a_teams_call_that_ends_keeps_the_live_jitsi_calls_markers() {
    let mut hub = connected_jitsi_call();
    report_tiles(&mut hub, &[("b7c41d02", "Browser")]);
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::ParticipantMarks(CallParticipantMarks {
            states: vec![state("b7c41d02", true, false)],
            dominant_speaker: Some("b7c41d02".into()),
        }),
    );

    // A stale end from another **Account** wipes the cockpit (one live **Call**), so the
    // markers the Jitsi **Provider** reported are read where the Hub keeps them.
    hub.apply_call_event(
        AccountId("teams:org:1".into()),
        CallEvent::State(CallState::Ended),
    );

    let kept = hub
        .call_participant_marks
        .as_ref()
        .map(|(account, marks)| (account.clone(), marks.dominant_speaker.clone()));
    assert_eq!(
        kept,
        Some((jitsi_hub_account_id(), Some("b7c41d02".to_string())))
    );
}

#[test]
fn the_call_stage_tiles_carry_the_dominant_speaker_and_mute_the_hub_returned() {
    let mut hub = connected_jitsi_call();
    report_tiles(&mut hub, &[("b7c41d02", "Browser"), ("c9d8e7f6", "Grace")]);
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::ParticipantMarks(CallParticipantMarks {
            states: vec![state("b7c41d02", true, false)],
            dominant_speaker: Some("c9d8e7f6".into()),
        }),
    );

    let tiles: Vec<(String, Option<bool>, bool)> = hub
        .call_stage_view_model()
        .expect("call stage")
        .remote_tiles
        .into_iter()
        .map(|t| (t.participant_id, t.muted, t.dominant_speaker))
        .collect();

    assert_eq!(
        tiles,
        vec![
            ("b7c41d02".to_string(), Some(true), false),
            ("c9d8e7f6".to_string(), None, true),
        ]
    );
}
