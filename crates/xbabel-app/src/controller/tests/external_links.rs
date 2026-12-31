//! `msteams:` links from other applications (hub-upstream-ui-ports 40).

use super::stream_message_links::{CHANNEL, DIRECT, GROUP, hub_on};
use super::*;
use crate::controller::ExternalLinkStep;

const NOW: i64 = 1_796_126_400;

fn hub() -> HubController {
    hub_on("teams-org", SessionHealth::Connected)
}

fn open_id(hub: &HubController) -> Option<&str> {
    hub.open_thread().map(|open| open.conversation_id.as_str())
}

fn body(step: Option<ExternalLinkStep>) -> &'static str {
    match step {
        Some(ExternalLinkStep::NotOpened { body, .. }) => body,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_message_link_opens_its_stream_at_the_message() {
    let mut hub = hub();
    let step = hub.receive_external_link(&format!("msteams:/l/message/{GROUP}/7"), NOW);
    assert_eq!(step, Some(ExternalLinkStep::StreamOpened));
    hub.settle_open_history();
    assert_eq!(
        (open_id(&hub), hub.section()),
        (Some(GROUP), HubSection::Groups)
    );
    assert_eq!(hub.linked_message_to_show().as_deref(), Some("7"));
    assert_eq!(hub.poll_external_link(NOW + 1), None, "opened once");
}

#[test]
fn a_conversation_or_channel_link_opens_that_stream() {
    for (path, id, section) in [
        (
            format!("l/chat/{GROUP}/conversations"),
            GROUP,
            HubSection::Groups,
        ),
        (
            format!("l/channel/{CHANNEL}/x"),
            CHANNEL,
            HubSection::Channels,
        ),
    ] {
        let mut hub = hub();
        let step = hub.receive_external_link(&format!("msteams:/{path}"), NOW);
        assert_eq!(step, Some(ExternalLinkStep::StreamOpened));
        assert_eq!((open_id(&hub), hub.section()), (Some(id), section));
    }
}

#[test]
fn a_meeting_link_waits_on_calls_for_the_click() {
    let mut hub = hub();
    let step = hub.receive_external_link("msteams:/l/meetup-join/19%3ameeting_a/0", NOW);
    assert_eq!(
        step,
        Some(ExternalLinkStep::MeetingShown {
            url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_a/0".into()
        })
    );
    assert_eq!(hub.section(), HubSection::Calls);
    assert!(hub.active_stage().is_none() && hub.call_banner().is_none());
}

#[test]
fn a_link_to_an_unknown_conversation_leaves_the_open_surface() {
    let mut hub = hub();
    let step = hub.receive_external_link("msteams:/l/chat/19:other@thread.v2", NOW);
    assert_eq!(
        body(step),
        "No account in xbabel knows this chat or channel."
    );
    assert_eq!(
        (open_id(&hub), hub.section()),
        (Some(DIRECT), HubSection::Chats)
    );
}

#[test]
fn an_unreadable_link_says_so_and_changes_nothing() {
    let mut hub = hub();
    let step = hub.receive_external_link("msteams:/l/call/0/0?users=ada@example.org", NOW);
    assert_eq!(body(step), "xbabel cannot open this Teams link.");
    assert_eq!(
        (open_id(&hub), hub.section()),
        (Some(DIRECT), HubSection::Chats)
    );
    assert!(hub.call_banner().is_none());
}

#[test]
fn a_link_waits_a_minute_for_an_account_that_is_not_ready() {
    let mut hub = hub_on("teams-org", SessionHealth::NeedsSignIn);
    let link = format!("msteams:/l/chat/{GROUP}");
    assert_eq!(hub.receive_external_link(&link, NOW), None);
    assert_eq!(hub.poll_external_link(NOW + 59), None);
    body(hub.poll_external_link(NOW + 60));
    assert_eq!(hub.poll_external_link(NOW + 61), None, "said once");
}

#[test]
fn a_link_never_reaches_the_status_line_that_is_logged() {
    let mut hub = hub();
    hub.receive_external_link("msteams:/l/chat/19:secret@thread.v2", NOW);
    assert_eq!(hub.chat_error(), None);
}
