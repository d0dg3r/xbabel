//! Joining a Teams Org meeting: by its link, and from a **Conversation** without a chat message id.

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{AccountId, CallProvider, CallState, CallTarget};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall, to_calling_spec};
use xbabel_teams::teams_engine::calling::CallSpec;

#[test]
fn joining_a_meeting_from_a_conversation_passes_no_message_id() {
    let meeting_target = CallTarget::Meeting {
        url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc%40thread.v2/0?context=%7B%22Tid%22%3A%22tenant-1%22%2C%22Oid%22%3A%22org-1%22%7D".into(),
        conversation_id: Some("19:meeting_abc@thread.v2".into()),
        tenant_id: Some("tenant-1".into()),
        organizer_id: Some("org-1".into()),
        meeting_data_json: None,
        message_id: None,
    };

    match to_calling_spec(&meeting_target).expect("meeting spec") {
        CallSpec::Meeting(target) => {
            assert_eq!(target.thread_id, "19:meeting_abc@thread.v2");
            assert_eq!(target.tenant_id, "tenant-1");
            assert_eq!(target.organizer_id, "org-1");
            assert_eq!(target.message_id, None);
        }
        other => panic!("expected CallSpec::Meeting, got {other:?}"),
    }
}

#[test]
fn joining_a_meeting_from_a_url_with_a_message_id_passes_that_id() {
    let meeting_target = CallTarget::Meeting {
        url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc%40thread.v2/1760600081000?context=%7B%22Tid%22%3A%22tenant-1%22%2C%22Oid%22%3A%22org-1%22%7D".into(),
        conversation_id: Some("19:meeting_abc@thread.v2".into()),
        tenant_id: Some("tenant-1".into()),
        organizer_id: Some("org-1".into()),
        meeting_data_json: None,
        message_id: None,
    };

    match to_calling_spec(&meeting_target).expect("meeting spec") {
        CallSpec::Meeting(target) => {
            assert_eq!(target.message_id.as_deref(), Some("1760600081000"));
        }
        other => panic!("expected CallSpec::Meeting, got {other:?}"),
    }
}

#[test]
fn mapping_prefers_the_meeting_target_message_id_over_the_url() {
    let meeting_target = CallTarget::Meeting {
        url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc%40thread.v2/0?context=%7B%22Tid%22%3A%22tenant-1%22%2C%22Oid%22%3A%22org-1%22%7D".into(),
        conversation_id: Some("19:meeting_abc@thread.v2".into()),
        tenant_id: Some("tenant-1".into()),
        organizer_id: Some("org-1".into()),
        meeting_data_json: None,
        message_id: Some("1760600081000".into()),
    };

    match to_calling_spec(&meeting_target).expect("meeting spec") {
        CallSpec::Meeting(target) => {
            assert_eq!(target.message_id.as_deref(), Some("1760600081000"));
        }
        other => panic!("expected CallSpec::Meeting, got {other:?}"),
    }
}

#[test]
fn mapping_treats_a_meeting_target_message_id_of_zero_as_empty() {
    let meeting_target = CallTarget::Meeting {
        url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc%40thread.v2/0?context=%7B%22Tid%22%3A%22tenant-1%22%2C%22Oid%22%3A%22org-1%22%7D".into(),
        conversation_id: Some("19:meeting_abc@thread.v2".into()),
        tenant_id: Some("tenant-1".into()),
        organizer_id: Some("org-1".into()),
        meeting_data_json: None,
        message_id: Some("0".into()),
    };

    match to_calling_spec(&meeting_target).expect("meeting spec") {
        CallSpec::Meeting(target) => {
            assert_eq!(target.message_id, None);
        }
        other => panic!("expected CallSpec::Meeting, got {other:?}"),
    }
}

#[test]
fn joins_scheduled_org_teams_meeting_as_call_via_fake_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    let url = "https://teams.microsoft.com/l/meetup-join/org-room";

    call.join_meeting(url)
        .expect("Org scheduled meeting joins as a Call");

    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(log.borrow().as_slice(), &[format!("join:{url}")]);
}
