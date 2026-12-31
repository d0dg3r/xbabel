use std::cell::RefCell;
use std::rc::Rc;

use super::super::tests::hub_in_org_1_1;
use super::*;

const TEAMS: &str = "https://teams.microsoft.com/l/meetup-join/19%3ameeting_a%40thread.v2/0";
const JITSI: &str = "https://meet.jit.si/standup";

type Log = Rc<RefCell<Vec<String>>>;

/// The **Hub** after its first **Call** ended.
fn idle_hub() -> (HubController, AccountId, Log) {
    let (mut hub, org, log) = hub_in_org_1_1();
    hub.hangup_call(&org).expect("hang up");
    log.borrow_mut().clear();
    (hub, org, log)
}

fn in_the_room() -> (HubController, AccountId, Log) {
    let (mut hub, org, log) = idle_hub();
    hub.join_meeting_link_with(TEAMS, MeetingSound::Room, 11)
        .expect("joins");
    (hub, org, log)
}

/// Joins and where the sound goes, without the device setup every **Call** starts with.
fn joins_and_sound(log: &Log) -> Vec<String> {
    let log = log.borrow();
    let told = log
        .iter()
        .filter(|entry| entry.starts_with("join:") || entry.starts_with("room-sound:"));
    told.cloned().collect()
}

fn event_with(url: &str, platform: MeetingPlatform) -> UnifiedEvent {
    UnifiedEvent {
        id: "standup".into(),
        source_accounts: vec![AccountId("teams-org".into())],
        meeting_links: vec![MeetingLink {
            platform,
            url: url.into(),
        }],
        ..UnifiedEvent::default()
    }
}

#[test]
fn a_teams_meeting_offers_the_sound_of_the_room_and_another_one_does_not() {
    let (hub, ..) = idle_hub();
    assert!(hub.meeting_link_offers_room_sound());
    assert!(hub.event_offers_room_sound(&event_with(TEAMS, MeetingPlatform::Teams)));
    assert!(!hub.event_offers_room_sound(&event_with(JITSI, MeetingPlatform::Jitsi)));
}

#[test]
fn the_call_starts_muted_and_the_line_says_where_the_sound_is() {
    let (mut hub, org, log) = in_the_room();
    assert_eq!(
        joins_and_sound(&log),
        [format!("join:{TEAMS}"), "room-sound:true".to_owned()]
    );
    let told = log.borrow().len();
    assert!(hub.is_call_muted());
    let view = hub.room_sound_view().expect("line");
    assert_eq!(
        view.text,
        "Der Ton kommt vom Raum. Dieser Computer ist stumm und spielt nichts ab."
    );
    // Neither the mute button nor the volume makes this computer heard or play.
    hub.toggle_mute(&org).expect("no error");
    hub.set_call_volume(&org, 80).expect("no error");
    assert!(hub.is_call_muted());
    assert_eq!(hub.call_volume_view(), None);
    assert_eq!(log.borrow().len(), told, "the Provider hears of neither");
}

#[test]
fn one_press_brings_the_sound_to_this_computer_and_leaves_the_microphone_muted() {
    let (mut hub, org, log) = in_the_room();
    hub.use_computer_sound(&org).expect("switches");
    assert_eq!(log.borrow().last().unwrap(), "room-sound:false");
    assert_eq!(hub.room_sound_view(), None);
    assert!(hub.is_call_muted());
    assert_eq!(hub.call_volume_view().expect("volume").percent, 100);
    hub.toggle_mute(&org).expect("unmutes");
    assert!(!hub.is_call_muted());
}

#[test]
fn the_choice_holds_for_one_call() {
    let (mut hub, org, log) = in_the_room();
    hub.hangup_call(&org).expect("hang up");
    log.borrow_mut().clear();
    hub.join_meeting_link(TEAMS, 12).expect("joins");
    assert_eq!(joins_and_sound(&log), [format!("join:{TEAMS}")]);
    assert_eq!(hub.room_sound_view(), None);
    assert!(!hub.is_call_muted());
}

#[test]
fn a_meeting_that_cannot_leave_the_sound_to_the_room_is_not_joined() {
    let (mut hub, _, log) = idle_hub();
    let refused = hub.join_meeting_link_with(JITSI, MeetingSound::Room, 11);
    assert_eq!(
        refused.expect_err("refused").message,
        "Ton des Raums gibt es nur für Teams-Besprechungen mit einem Arbeitskonto."
    );
    assert!(log.borrow().is_empty());
    assert!(hub.active_stage().is_none());
}
