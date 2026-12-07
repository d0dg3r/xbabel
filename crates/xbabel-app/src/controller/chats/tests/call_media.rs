use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::*;

#[test]
fn hangup_and_a_remote_end_clear_the_incoming_call_a_meeting_stage_reads() {
    let (mut hung_up, account_id) = quiet_incoming_on_a_borrowed_session();
    hung_up.hangup_call(&account_id).expect("hangup");
    assert!(!hung_up.incoming_call_on_meeting_stage());

    let (mut ended, account_id) = quiet_incoming_on_a_borrowed_session();
    ended.apply_call_event(account_id, xbabel_core::CallEvent::State(CallState::Ended));
    assert!(!ended.incoming_call_on_meeting_stage());
}

#[test]
fn sending_in_active_call_conversation_succeeds_while_in_call() {
    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    assert_eq!(hub.session_use(&org), SessionUse::InCall);

    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open in-call conversation");
    hub.send_conversation_text("19:ada_me@unq.gbl.spaces", "on my way")
        .expect("sending in active Call Conversation must succeed while InCall");

    let lines = &hub.open_thread().expect("open").lines;
    assert_eq!(lines.last().map(|l| l.body.as_str()), Some("on my way"));
}

#[test]
fn sending_in_other_conversation_succeeds_while_in_call() {
    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    assert_eq!(hub.session_use(&org), SessionUse::InCall);

    hub.send_conversation_text("19:bob_me@unq.gbl.spaces", "ping bob")
        .expect("sending in another Conversation must succeed while InCall");
}

#[test]
fn incoming_call_chat_message_increments_unread_when_collapsed_and_clears_on_expand() {
    use chrono::Utc;
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    assert!(hub.is_call_chat_open());
    assert_eq!(hub.call_chat_unread_count(), 0);

    hub.collapse_call_chat();
    assert!(!hub.is_call_chat_open());

    for (id, text) in [("m-live-1", "first"), ("m-live-2", "second")] {
        hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
            account_id: org.clone(),
            event: MessageEvent {
                resource_type: "NewMessage".into(),
                kind: EventKind::NewMessage,
                conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
                message_id: Some(id.into()),
                received_at: Utc::now(),
            },
            line: Some(ChatLine::plain(id, text)),
        });
    }
    assert_eq!(hub.call_chat_unread_count(), 2);

    hub.expand_call_chat();
    assert!(hub.is_call_chat_open());
    assert_eq!(hub.call_chat_unread_count(), 0);
    assert_eq!(
        hub.call_chat_lines().last().map(|l| l.body.as_str()),
        Some("second")
    );
}

#[test]
fn incoming_call_chat_message_does_not_increment_toggle_unread_when_expanded() {
    use chrono::Utc;
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    assert!(hub.is_call_chat_open());

    hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
        account_id: org.clone(),
        event: MessageEvent {
            resource_type: "NewMessage".into(),
            kind: EventKind::NewMessage,
            conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
            message_id: Some("m-live-open".into()),
            received_at: Utc::now(),
        },
        line: Some(ChatLine::plain("m-live-open", "seen live")),
    });
    assert_eq!(hub.call_chat_unread_count(), 0);

    // Unrelated conversation message also does not increment the Call Chat toggle unread count.
    hub.collapse_call_chat();
    hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
        account_id: org,
        event: MessageEvent {
            resource_type: "NewMessage".into(),
            kind: EventKind::NewMessage,
            conversation_id: Some("19:bob_me@unq.gbl.spaces".into()),
            message_id: Some("m-bob-1".into()),
            received_at: Utc::now(),
        },
        line: Some(ChatLine::plain("m-bob-1", "other chat")),
    });
    assert_eq!(hub.call_chat_unread_count(), 0);
}

#[test]
fn personal_1to1_leaves_the_org_call_up() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };

    struct TurnPage;
    impl PersonalPageExchange for TurnPage {
        fn exchange(
            &mut self,
            _method: &str,
            url: &str,
            _body: &serde_json::Value,
        ) -> Result<serde_json::Value, ProviderError> {
            if url == "https://edge.skype.com/trap/tokens" {
                return Ok(serde_json::json!({
                    "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
                }));
            }
            Ok(serde_json::json!({}))
        }
    }

    let (mut hub, org, personal) = hub_with_org_and_personal_directory();
    let org_log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&org_log)),
    ));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(TurnPage)))),
    ));

    let org_rows = hub
        .search_directory_in_context("Ada")
        .expect("Org DirectoryPerson");
    hub.call_directory_person(&org_rows[0].directory_person, CallStartMedia::Audio)
        .expect("Org Call connects");
    assert_eq!(hub.session_use(&org), SessionUse::InCall);

    let personal_rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal DirectoryPerson");
    let mia = personal_rows
        .iter()
        .find(|row| row.directory_person.id == "mia-personal")
        .expect("Mia is the Personal DirectoryPerson")
        .directory_person
        .clone();
    hub.call_directory_person(&mia, CallStartMedia::Audio)
        .expect("Personal 1:1 dials beside the Org Call");

    assert_eq!(hub.session_use(&org), SessionUse::InCall);
    assert!(
        !org_log.borrow().iter().any(|entry| entry == "hangup"),
        "the Org Call on the other Account stays up, log={:?}",
        org_log.borrow()
    );
    assert_eq!(
        hub.call_banner()
            .map(|banner| (banner.account_id.0.as_str(), banner.state)),
        Some(("teams-personal", CallState::Dialing))
    );
    assert!(hub.active_stage().is_none());
}

#[test]
fn answering_personal_page_progress_connects_on_the_call_surface() {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use xbabel_core::CallState;
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };

    struct ProgressPage {
        calls: Rc<RefCell<Vec<String>>>,
        given: Cell<bool>,
    }
    impl PersonalPageExchange for ProgressPage {
        fn exchange(
            &mut self,
            method: &str,
            url: &str,
            body: &serde_json::Value,
        ) -> Result<serde_json::Value, ProviderError> {
            self.calls
                .borrow_mut()
                .push(format!("{method} {url} {body}"));
            if url == "https://edge.skype.com/trap/tokens" {
                return Ok(serde_json::json!({
                    "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
                }));
            }
            Ok(serde_json::json!({}))
        }

        fn last_progress(&mut self) -> Result<Option<serde_json::Value>, ProviderError> {
            if self.given.get() {
                return Ok(None);
            }
            self.given.set(true);
            Ok(Some(serde_json::json!({
                "participants": {
                    "from": { "id": "8:live:ada", "displayName": "Ada" }
                },
                "groupChat": { "threadId": "19:me-personal_ada@unq.gbl.spaces" },
                "turnPassword": "TURN-PASSWORD-FAKE"
            })))
        }
    }

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let calls = Rc::new(RefCell::new(Vec::new()));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(ProgressPage {
            calls: Rc::clone(&calls),
            given: Cell::new(false),
        })))),
    ));
    hub.poll_calls(9);
    assert_eq!(
        hub.incoming_call_banner().map(|banner| banner.caller_name),
        Some("Ada".to_string())
    );

    hub.answer_call(&personal)
        .expect("Annehmen connects the Personal Call");

    assert!(hub.incoming_call_banner().is_none());
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    let posted = calls.borrow().join("\n");
    assert!(
        posted.contains("https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/19%3Ame-personal_ada%40unq.gbl.spaces/updateEndpointMetadata"),
        "Annehmen posts the Personal metadata path, got {posted}"
    );
    assert!(
        !posted.contains("epconv") && !posted.contains("TURN-PASSWORD-FAKE"),
        "Annehmen stays off the Org route and out of the TURN password, got {posted}"
    );
    assert!(hub.active_stage().is_none());
}

#[test]
fn hanging_up_a_personal_1to1_clears_the_call_surface() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallState, ConversationKind, ConversationSummary};
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };

    struct RecordingPage {
        calls: Rc<RefCell<Vec<String>>>,
    }
    impl PersonalPageExchange for RecordingPage {
        fn exchange(
            &mut self,
            method: &str,
            url: &str,
            body: &serde_json::Value,
        ) -> Result<serde_json::Value, ProviderError> {
            self.calls
                .borrow_mut()
                .push(format!("{method} {url} {body}"));
            if url == "https://edge.skype.com/trap/tokens" {
                return Ok(serde_json::json!({
                    "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
                }));
            }
            Ok(serde_json::json!({}))
        }
    }

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:me-personal_ada@unq.gbl.spaces";
    hub.cached_conversations = vec![ConversationSummary {
        id: conversation_id.into(),
        account_id: personal.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: Some("8:live:ada".into()),
    }];
    let calls = Rc::new(RefCell::new(Vec::new()));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })))),
    ));
    hub.place_call(conversation_id)
        .expect("Anrufen on the Personal 1:1");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );

    hub.hangup_call(&personal)
        .expect("Auflegen leaves the Personal Call");

    assert!(hub.call_banner().is_none());
    let posted = calls.borrow().join("\n");
    assert!(
        posted.contains("https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/19%3Ame-personal_ada%40unq.gbl.spaces/leave"),
        "Auflegen posts Personal leave, got {posted}"
    );
    assert!(
        !posted.contains("epconv"),
        "Auflegen must not use the Org route, got {posted}"
    );
    assert!(hub.active_stage().is_none());
}

#[test]
fn personal_direct_conversation_header_offers_anrufen_and_video_and_starts_call() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState, ConversationKind, ConversationSummary};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![ConversationSummary {
                id: conversation_id.into(),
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
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        FakePersonalCallTransport::recording(Rc::clone(&log)),
    ));
    hub.refresh_live_inbox();

    let actions = hub
        .conversation_header_call_actions(conversation_id)
        .expect("Personal 1:1 header offers Anrufen and Video");
    assert!(actions.can_dial);
    assert_eq!(actions.audio_label, "Anrufen");
    assert_eq!(actions.video_label, "Video");

    hub.place_call_with_media(conversation_id, CallStartMedia::Audio)
        .expect("Anrufen from the Personal 1:1 header starts the Call");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert!(!hub.active_call_camera());
    assert!(hub.active_stage().is_none());
    assert_eq!(
        log.borrow().as_slice(),
        [format!("place:{conversation_id}")]
    );
}

#[test]
fn personal_group_conversation_offers_no_call_action() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:personal-group@thread.v2";
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![ConversationSummary {
                id: conversation_id.into(),
                account_id: personal.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Group,
                title: "Familie".into(),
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
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal,
        FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.refresh_live_inbox();

    let group = hub
        .visible_conversations()
        .into_iter()
        .find(|chat| chat.id == conversation_id)
        .expect("Personal group Conversation is listed");
    assert_eq!(group.kind, ConversationKind::Group);
    assert!(
        hub.conversation_header_call_actions(conversation_id)
            .is_none()
    );
}

#[test]
fn incoming_personal_call_shows_banner_with_caller_and_video() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{IncomingCallOffer, Participant};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    );
    call.ring_incoming(IncomingCallOffer {
        ring_id: 7,
        caller: Participant {
            id: "mia-personal".into(),
            display_name: "Mia Keller".into(),
            email: Some("mia@example.test".into()),
        },
        conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
        video: true,
        is_group: false,
        subject: None,
    });
    hub.attach_personal_library_call(call);

    hub.poll_calls(14);

    let banner = hub
        .incoming_call_banner()
        .expect("incoming Personal Call uses the existing banner");
    assert_eq!(banner.caller_name, "Mia Keller");
    assert!(banner.video);
    assert_eq!(banner.media_indicator_label, "Video");
    assert_eq!(banner.title, "Eingehender Video-Call · Mia Keller · Privat");
    assert_eq!(banner.accept_audio_label, "Annehmen (Audio)");
    assert_eq!(banner.accept_video_label, "Annehmen (Video)");
    assert_eq!(banner.reject_label, "Ablehnen");
}

#[test]
fn answering_personal_call_with_audio_connects() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallState, IncomingCallOffer, Participant};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    );
    call.ring_incoming(IncomingCallOffer {
        ring_id: 8,
        caller: Participant {
            id: "mia-personal".into(),
            display_name: "Mia Keller".into(),
            email: Some("mia@example.test".into()),
        },
        conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
        video: false,
        is_group: false,
        subject: None,
    });
    hub.attach_personal_library_call(call);
    hub.poll_calls(14);

    hub.answer_call(&personal)
        .expect("Annehmen with audio connects the Personal Call");

    assert!(hub.incoming_call_banner().is_none());
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert!(!hub.active_call_camera());
    assert!(hub.active_stage().is_none());
}

#[test]
fn answering_personal_call_with_video_connects_with_camera_on() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState, IncomingCallOffer, Participant};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        FakePersonalCallTransport::recording(Rc::clone(&log)),
    );
    call.ring_incoming(IncomingCallOffer {
        ring_id: 9,
        caller: Participant {
            id: "mia-personal".into(),
            display_name: "Mia Keller".into(),
            email: Some("mia@example.test".into()),
        },
        conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
        video: true,
        is_group: false,
        subject: None,
    });
    hub.attach_personal_library_call(call);
    hub.poll_calls(14);

    hub.answer_call_with_media(&personal, CallStartMedia::Video)
        .expect("Annehmen with video connects the Personal Call");

    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert!(hub.active_call_camera());
    assert!(hub.incoming_call_banner().is_none());
    assert_eq!(
        log.borrow().as_slice(),
        ["ring:9".to_string(), "answer:video".to_string()]
    );
    assert!(hub.active_stage().is_none());
}

#[test]
fn rejecting_personal_call_stops_ring_without_connected_call() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallState, IncomingCallOffer, Participant};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    );
    call.ring_incoming(IncomingCallOffer {
        ring_id: 10,
        caller: Participant {
            id: "mia-personal".into(),
            display_name: "Mia Keller".into(),
            email: Some("mia@example.test".into()),
        },
        conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
        video: false,
        is_group: false,
        subject: None,
    });
    hub.attach_personal_library_call(call);
    let alert = hub.poll_calls(14).expect("Personal Call rings");
    assert!(alert.sound);
    assert!(hub.incoming_call_banner().is_some());

    hub.reject_call(&personal)
        .expect("Ablehnen stops the Personal ring");

    assert!(hub.incoming_call_banner().is_none());
    assert_ne!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert!(hub.active_call_account().is_none());
    assert!(hub.active_stage().is_none());
}

#[test]
fn hanging_up_connected_personal_call_ends_it() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{IncomingCallOffer, Participant};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    );
    call.ring_incoming(IncomingCallOffer {
        ring_id: 11,
        caller: Participant {
            id: "mia-personal".into(),
            display_name: "Mia Keller".into(),
            email: Some("mia@example.test".into()),
        },
        conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
        video: false,
        is_group: false,
        subject: None,
    });
    hub.attach_personal_library_call(call);
    hub.poll_calls(14);
    hub.answer_call(&personal).expect("connected Personal Call");

    hub.hangup_call(&personal)
        .expect("Auflegen ends the connected Personal Call");

    assert!(hub.call_banner().is_none());
    assert!(hub.incoming_call_banner().is_none());
    assert!(hub.active_call_account().is_none());
    assert!(hub.active_stage().is_none());
}

struct PageCallControls {
    calls: Rc<RefCell<Vec<String>>>,
    open: Rc<Cell<bool>>,
}

impl xbabel_teams::personal_call::PersonalPageExchange for PageCallControls {
    fn exchange(
        &mut self,
        method: &str,
        url: &str,
        _body: &serde_json::Value,
    ) -> Result<serde_json::Value, xbabel_core::ProviderError> {
        self.calls.borrow_mut().push(format!("{method} {url}"));
        if url == "https://edge.skype.com/trap/tokens" {
            return Ok(serde_json::json!({
                "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
            }));
        }
        Ok(serde_json::json!({}))
    }

    fn accept_ringing(&mut self, label: &str) -> Result<(), xbabel_core::ProviderError> {
        self.calls.borrow_mut().push(label.to_owned());
        Ok(())
    }

    fn press_call_control(&mut self, label: &str) -> Result<(), xbabel_core::ProviderError> {
        self.calls.borrow_mut().push(label.to_owned());
        Ok(())
    }

    fn call_controls_open(&mut self) -> Option<bool> {
        Some(self.open.get())
    }
}

#[test]
fn hanging_up_an_answered_personal_call_without_a_conversation_id_clears_the_banner() {
    use xbabel_teams::personal_call::{LivePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn xbabel_teams::personal_call::PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(PageCallControls {
            calls: Rc::clone(&calls),
            open: Rc::new(Cell::new(true)),
        })));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        LivePersonalCallTransport::on_page(page),
    );
    call.ingest_incoming_progress(&serde_json::json!({
        "participants": {
            "from": { "id": "8:live:ada", "displayName": "Ada" }
        }
    }))
    .expect("incoming progress without a conversation id still rings");
    hub.attach_personal_library_call(call);
    hub.poll_calls(14);
    hub.answer_call(&personal)
        .expect("answer without a conversation id");

    hub.hangup_call(&personal)
        .expect("hangup without a conversation id still ends the Call");

    assert!(
        calls.borrow().iter().any(|line| line == "Hang up"),
        "hangup must press the page Hang up control, got {:?}",
        calls.borrow()
    );
    assert!(
        hub.call_banner().is_none(),
        "the Call banner stays after hangup"
    );
    assert!(hub.incoming_call_banner().is_none());
    assert!(hub.active_call_account().is_none());
}

#[test]
fn polling_drops_the_personal_banner_when_the_page_call_ends() {
    use xbabel_teams::personal_call::{LivePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let open = Rc::new(Cell::new(true));
    let page: Rc<RefCell<Box<dyn xbabel_teams::personal_call::PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(PageCallControls {
            calls: Rc::new(RefCell::new(Vec::new())),
            open: Rc::clone(&open),
        })));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        LivePersonalCallTransport::on_page(page),
    );
    call.ingest_incoming_progress(&serde_json::json!({
        "participants": {
            "from": { "id": "8:live:ada", "displayName": "Ada" }
        }
    }))
    .expect("incoming progress rings");
    hub.attach_personal_library_call(call);
    hub.poll_calls(14);
    assert!(
        hub.call_banner().is_some(),
        "the banner is up while the page call is open"
    );

    open.set(false);
    hub.poll_calls(14);

    assert!(
        hub.call_banner().is_none(),
        "the banner stays after the page call has ended"
    );
    assert!(hub.active_call_account().is_none());
}

#[test]
fn rejecting_a_personal_call_without_a_conversation_id_clears_the_banner() {
    use xbabel_teams::personal_call::{LivePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn xbabel_teams::personal_call::PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(PageCallControls {
            calls: Rc::clone(&calls),
            open: Rc::new(Cell::new(true)),
        })));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        LivePersonalCallTransport::on_page(page),
    );
    call.ingest_incoming_progress(&serde_json::json!({
        "participants": {
            "from": { "id": "8:live:ada", "displayName": "Ada" }
        }
    }))
    .expect("incoming progress rings");
    hub.attach_personal_library_call(call);
    hub.poll_calls(14);

    hub.reject_call(&personal)
        .expect("reject without a conversation id still ends the ring");

    assert!(
        calls.borrow().iter().any(|line| line == "Decline call"),
        "reject must press the page Decline control, got {:?}",
        calls.borrow()
    );
    assert!(hub.call_banner().is_none());
    assert!(hub.incoming_call_banner().is_none());
}

#[test]
fn mute_and_unmute_on_connected_personal_call_follow_org_control() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{IncomingCallOffer, Participant};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        FakePersonalCallTransport::recording(Rc::clone(&log)),
    );
    call.ring_incoming(IncomingCallOffer {
        ring_id: 12,
        caller: Participant {
            id: "mia-personal".into(),
            display_name: "Mia Keller".into(),
            email: Some("mia@example.test".into()),
        },
        conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
        video: false,
        is_group: false,
        subject: None,
    });
    hub.attach_personal_library_call(call);
    hub.poll_calls(14);
    hub.answer_call(&personal).expect("connected Personal Call");
    assert!(!hub.is_call_muted());
    assert_eq!(hub.call_mute_toggle_label(), "Stumm");

    assert!(hub.toggle_mute(&personal).expect("mute"));
    assert!(hub.is_call_muted());
    assert_eq!(hub.call_mute_toggle_label(), "Stumm aufheben");

    assert!(!hub.toggle_mute(&personal).expect("unmute"));
    assert!(!hub.is_call_muted());
    assert_eq!(hub.call_mute_toggle_label(), "Stumm");

    let mute_log: Vec<String> = log
        .borrow()
        .iter()
        .filter(|entry| entry.starts_with("mute:"))
        .cloned()
        .collect();
    assert_eq!(
        mute_log,
        ["mute:true".to_string(), "mute:false".to_string()]
    );
}

#[test]
fn personal_call_leaves_the_org_call_on_the_other_account() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, org, personal) = hub_with_org_and_personal_directory();
    let org_log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&org_log)),
    ));
    let personal_log = Rc::new(RefCell::new(Vec::new()));
    let personal_transport = FakePersonalCallTransport::recording(Rc::clone(&personal_log));
    let remote_answered = personal_transport.remote_answered();
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        personal_transport,
    ));

    let org_rows = hub
        .search_directory_in_context("Ada")
        .expect("Org DirectoryPerson");
    hub.call_directory_person(&org_rows[0].directory_person, CallStartMedia::Audio)
        .expect("Org Call connects");
    assert_eq!(
        hub.call_banner()
            .map(|banner| { (banner.account_id.0.as_str(), banner.state,) }),
        Some(("teams-org", CallState::Connected))
    );
    assert_eq!(hub.session_use(&org), SessionUse::InCall);

    let personal_rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal DirectoryPerson");
    let mia = personal_rows
        .iter()
        .find(|row| row.directory_person.id == "mia-personal")
        .expect("Mia is the Personal DirectoryPerson")
        .directory_person
        .clone();
    hub.call_directory_person(&mia, CallStartMedia::Audio)
        .expect("Personal Call dials beside the Org Call");
    remote_answered.set(true);
    hub.follow_call_state();

    assert_eq!(hub.session_use(&org), SessionUse::InCall);
    assert_eq!(hub.session_use(&personal), SessionUse::InCall);
    assert!(hub.account_call_busy(&org));
    assert!(hub.blocks_teams_join(&org));
    assert!(
        !org_log.borrow().iter().any(|entry| entry == "hangup"),
        "Personal Call must not hang up the Org Call, log={:?}",
        org_log.borrow()
    );
    assert_eq!(
        hub.call_banner()
            .map(|banner| { (banner.account_id.0.as_str(), banner.state) }),
        Some(("teams-personal", CallState::Connected))
    );
}

#[test]
fn answering_incoming_on_the_busy_account_ends_only_that_accounts_call() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState, IncomingCallOffer, Participant};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, org, personal) = hub_with_org_and_personal_directory();
    let org_log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&org_log)),
    ));
    let personal_log = Rc::new(RefCell::new(Vec::new()));
    let personal_transport = FakePersonalCallTransport::recording(Rc::clone(&personal_log));
    let remote_answered = personal_transport.remote_answered();
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        personal_transport,
    ));

    let org_rows = hub
        .search_directory_in_context("Ada")
        .expect("Org DirectoryPerson");
    let ada = org_rows
        .iter()
        .find(|row| row.directory_person.id == "ada-org")
        .expect("Ada is the Org DirectoryPerson")
        .directory_person
        .clone();
    hub.call_directory_person(&ada, CallStartMedia::Audio)
        .expect("Org Call connects");
    let mia_rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal DirectoryPerson");
    let mia = mia_rows
        .iter()
        .find(|row| row.directory_person.id == "mia-personal")
        .expect("Mia is the Personal DirectoryPerson")
        .directory_person
        .clone();
    hub.call_directory_person(&mia, CallStartMedia::Audio)
        .expect("Personal Call connects");
    remote_answered.set(true);
    hub.follow_call_state();
    assert_eq!(hub.session_use(&org), SessionUse::InCall);
    assert_eq!(hub.session_use(&personal), SessionUse::InCall);

    hub.receive_incoming_call_offer(
        &personal,
        IncomingCallOffer {
            ring_id: 21,
            caller: Participant {
                id: "mia-personal".into(),
                display_name: "Mia Keller".into(),
                email: Some("mia@example.test".into()),
            },
            conversation_id: Some("19:me-personal_new@unq.gbl.spaces".into()),
            video: false,
            is_group: false,
            subject: None,
        },
        14,
    );
    hub.answer_call(&personal)
        .expect("Annehmen ends only the busy Account's active Call");

    assert!(
        !org_log.borrow().iter().any(|entry| entry == "hangup"),
        "the Org Call on the other Account stays up, log={:?}",
        org_log.borrow()
    );
    assert_eq!(hub.session_use(&org), SessionUse::InCall);
    assert!(hub.account_call_busy(&org));
    assert!(
        personal_log.borrow().iter().any(|entry| entry == "hangup"),
        "the busy Account's active Call ends, log={:?}",
        personal_log.borrow()
    );
    assert_eq!(hub.session_use(&personal), SessionUse::InCall);
    assert_eq!(
        hub.call_banner()
            .map(|banner| { (banner.account_id.0.as_str(), banner.state) }),
        Some(("teams-personal", CallState::Connected))
    );
    assert!(hub.incoming_call_banner().is_none());
}

#[test]
fn rejecting_incoming_on_the_busy_account_leaves_the_active_call() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState, IncomingCallOffer, Participant};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, org, personal) = hub_with_org_and_personal_directory();
    let org_log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&org_log)),
    ));
    let personal_log = Rc::new(RefCell::new(Vec::new()));
    let personal_transport = FakePersonalCallTransport::recording(Rc::clone(&personal_log));
    let remote_answered = personal_transport.remote_answered();
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        personal_transport,
    ));

    let org_rows = hub
        .search_directory_in_context("Ada")
        .expect("Org DirectoryPerson");
    let ada = org_rows
        .iter()
        .find(|row| row.directory_person.id == "ada-org")
        .expect("Ada is the Org DirectoryPerson")
        .directory_person
        .clone();
    hub.call_directory_person(&ada, CallStartMedia::Audio)
        .expect("Org Call connects");
    let mia_rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal DirectoryPerson");
    let mia = mia_rows
        .iter()
        .find(|row| row.directory_person.id == "mia-personal")
        .expect("Mia is the Personal DirectoryPerson")
        .directory_person
        .clone();
    hub.call_directory_person(&mia, CallStartMedia::Audio)
        .expect("Personal Call connects");
    remote_answered.set(true);
    hub.follow_call_state();

    hub.receive_incoming_call_offer(
        &personal,
        IncomingCallOffer {
            ring_id: 22,
            caller: Participant {
                id: "mia-personal".into(),
                display_name: "Mia Keller".into(),
                email: Some("mia@example.test".into()),
            },
            conversation_id: Some("19:me-personal_new@unq.gbl.spaces".into()),
            video: false,
            is_group: false,
            subject: None,
        },
        14,
    );
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );

    hub.reject_call(&personal)
        .expect("Ablehnen leaves the active Call on the busy Account");

    assert!(
        !personal_log.borrow().iter().any(|entry| entry == "hangup"),
        "reject must not hang up the active Personal Call, log={:?}",
        personal_log.borrow()
    );
    assert!(
        personal_log.borrow().iter().any(|entry| entry == "reject"),
        "the incoming Call is declined, log={:?}",
        personal_log.borrow()
    );
    assert_eq!(hub.session_use(&personal), SessionUse::InCall);
    assert_eq!(
        hub.call_banner()
            .map(|banner| { (banner.account_id.0.as_str(), banner.state) }),
        Some(("teams-personal", CallState::Connected))
    );
    assert!(hub.incoming_call_banner().is_none());
    assert_eq!(hub.session_use(&org), SessionUse::InCall);
    assert!(
        !org_log.borrow().iter().any(|entry| entry == "hangup"),
        "the Org Call on the other Account stays up, log={:?}",
        org_log.borrow()
    );
}

#[test]
fn hub_call_toolbar_starts_and_stops_wayland_portal_share_mid_call() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ShareKind, SharePicker};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, org) = hub_with_org_call_and_chats();
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(
        TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        )
        .with_share_picker(SharePicker::Portal),
    );
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    hub.refresh_call_share_sources(&org)
        .expect("refresh share sources");
    let idle = hub.call_share_toolbar_state();
    assert_eq!(idle.picker, SharePicker::Portal);
    assert!(idle.sources.is_empty());
    assert!(!idle.sharing);
    assert_eq!(idle.toggle_label, "Bildschirm teilen");
    assert!(
        !log.borrow()
            .iter()
            .any(|entry| entry == "list_share_sources")
    );

    hub.start_portal_screen_share(&org, ShareKind::Screen)
        .expect("start portal share");
    let sharing = hub.call_share_toolbar_state();
    assert!(sharing.sharing);
    assert_eq!(sharing.toggle_label, "Freigabe beenden");

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    assert_eq!(hub.call_share_toolbar_state().toggle_label, "Stop sharing");

    hub.stop_screen_share(&org).expect("stop share");
    let stopped = hub.call_share_toolbar_state();
    assert!(!stopped.sharing);
    assert_eq!(stopped.toggle_label, "Share screen");
    assert!(
        log.borrow()
            .iter()
            .any(|e| e == "start_portal_share:screen")
    );
    assert!(log.borrow().iter().any(|e| e == "stop_share"));
}
