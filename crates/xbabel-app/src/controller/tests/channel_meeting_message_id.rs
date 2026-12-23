//! Calendar, **Today**, and a pasted link join a Teams Org meeting from the same URL path.

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_core::MeetingPlatform;
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

const CHANNEL_MEETING_URL: &str = "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc%40thread.v2/1760600081000?context=%7B%22Tid%22%3A%22tenant-1%22%2C%22Oid%22%3A%22org-1%22%7D";

fn org_call_hub() -> (HubController, Rc<RefCell<Vec<String>>>) {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(two_teams_config(), Box::new(store)).expect("boot");
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams:org:1".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    (hub, log)
}

#[test]
fn calendar_join_passes_a_meetup_join_url_with_a_message_id() {
    let (mut hub, log) = org_call_hub();
    hub.cached_events.push(UnifiedEvent {
        id: "channel-meet".into(),
        title: "Channel standup".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        source_accounts: vec![AccountId("teams:org:1".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: CHANNEL_MEETING_URL.into(),
        }],
        ..UnifiedEvent::default()
    });

    hub.join_event_meeting("channel-meet", 11)
        .expect("calendar join");

    assert_eq!(
        log.borrow().first().cloned(),
        Some(format!("join:{CHANNEL_MEETING_URL}"))
    );
}

#[test]
fn today_join_passes_a_meetup_join_url_with_a_message_id() {
    let (mut hub, log) = org_call_hub();
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    hub.cached_events.push(UnifiedEvent {
        id: "channel-meet".into(),
        title: "Channel standup".into(),
        start_epoch_secs: now.timestamp() - 60,
        end_epoch_secs: now.timestamp() + 3600,
        source_accounts: vec![AccountId("teams:org:1".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: CHANNEL_MEETING_URL.into(),
        }],
        ..UnifiedEvent::default()
    });

    hub.join_today_slot(now).expect("today join");

    assert_eq!(
        log.borrow().first().cloned(),
        Some(format!("join:{CHANNEL_MEETING_URL}"))
    );
}

#[test]
fn pasted_link_join_passes_a_meetup_join_url_with_a_message_id() {
    let (mut hub, log) = org_call_hub();

    hub.join_meeting_link(CHANNEL_MEETING_URL, 11)
        .expect("pasted-link join");

    assert_eq!(
        log.borrow().first().cloned(),
        Some(format!("join:{CHANNEL_MEETING_URL}"))
    );
}

#[test]
fn a_channel_post_has_no_join_button() {
    let thread = include_str!("../../ui_calendar/chat_thread.rs");
    assert!(!thread.contains("join_event_meeting"));
    assert!(!thread.contains("join_meeting_link"));
    assert!(!thread.contains("join_today_slot"));
    assert!(!thread.contains("join_meeting("));
}

#[test]
fn joining_a_meeting_by_link_does_not_open_its_meeting_chat() {
    let (mut hub, _log) = org_call_hub();

    hub.join_meeting_link(CHANNEL_MEETING_URL, 11)
        .expect("pasted-link join");

    assert_eq!(hub.active_call_meeting_chat(), None);
}
