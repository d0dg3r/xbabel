use std::time::{Duration, Instant};

use crate::controller::HubController;
use crate::controller::call_notice::tests::hub_in_org_meeting;
use crate::controller::tests::jitsi_participants::{connected_jitsi_call, report_tiles};
use xbabel_core::{AccountId, CallEvent, CallHoldState, CallState, InterfaceLanguage};

/// A meeting on Teams Org that began at `start`.
struct Meeting {
    hub: HubController,
    org: AccountId,
    start: Instant,
}

impl Meeting {
    fn joined() -> Self {
        let (mut hub, org, _) = hub_in_org_meeting();
        hub.apply_call_event(org.clone(), CallEvent::State(CallState::Connected));
        Self {
            hub,
            org,
            start: Instant::now(),
        }
    }

    /// Somebody was there and left at the start.
    fn left_alone() -> Self {
        let mut meeting = Self::joined();
        meeting.others(true);
        meeting.others(false);
        meeting.tick(0);
        meeting
    }

    fn hears(&mut self, event: CallEvent) {
        self.hub.apply_call_event(self.org.clone(), event);
    }

    fn others(&mut self, others: bool) {
        self.hears(CallEvent::OthersInMeeting(others));
    }

    fn tick(&mut self, seconds: u64) -> bool {
        let now = self.start + Duration::from_secs(seconds);
        self.hub.check_alone_in_meeting(now)
    }

    fn asked_at(&mut self, seconds: u64) -> Option<String> {
        self.tick(seconds);
        self.hub.call_alone_view().map(|view| view.text)
    }

    fn is_up(&self) -> bool {
        self.hub.active_call_account() == Some(&self.org)
    }
}

#[test]
fn the_hub_asks_after_ten_minutes_and_hangs_up_three_minutes_later() {
    let mut meeting = Meeting::left_alone();
    assert_eq!(meeting.asked_at(599), None);
    assert!(meeting.tick(600), "the question appears");
    let line = "Du bist allein in dieser Besprechung. Ohne Antwort legt xbabel in 3 Minuten auf.";
    assert_eq!(meeting.asked_at(601).as_deref(), Some(line));
    assert!(!meeting.tick(602), "nothing new to draw");

    meeting.hub.interface_language = InterfaceLanguage::English;
    let line =
        "You are the only one left in this meeting. Without an answer xbabel hangs up in a minute.";
    assert_eq!(meeting.asked_at(779).as_deref(), Some(line));
    assert!(meeting.is_up());

    assert!(meeting.tick(780));
    assert!(!meeting.is_up());
    assert_eq!(meeting.hub.call_alone_view(), None);
    assert_eq!(
        meeting.hub.take_meeting_notice().as_deref(),
        Some("You were alone in the meeting. xbabel hung up.")
    );
}

#[test]
fn waiting_for_the_first_person_never_counts() {
    let mut meeting = Meeting::joined();
    meeting.others(false);
    meeting.tick(0);
    assert_eq!(meeting.asked_at(7_200), None);
    assert!(meeting.is_up());
}

#[test]
fn somebody_who_joins_closes_the_question_and_the_time_starts_over() {
    let mut meeting = Meeting::left_alone();
    assert!(meeting.asked_at(650).is_some());
    meeting.others(true);
    assert_eq!(meeting.hub.call_alone_view(), None);
    meeting.others(false);
    assert_eq!(meeting.asked_at(700), None);
    assert_eq!(meeting.asked_at(1_299), None);
    assert!(meeting.asked_at(1_300).is_some());
}

#[test]
fn who_stays_is_asked_again_only_after_somebody_was_there() {
    let mut meeting = Meeting::left_alone();
    assert!(meeting.asked_at(610).is_some());
    meeting.hub.stay_alone_in_meeting();
    assert_eq!(meeting.hub.call_alone_view(), None);
    // The next roster still names nobody else.
    meeting.others(false);
    assert_eq!(meeting.asked_at(9_000), None);
    meeting.others(true);
    meeting.others(false);
    meeting.tick(9_001);
    assert!(meeting.asked_at(9_601).is_some());
}

#[test]
fn on_hold_and_in_the_lobby_nobody_is_asked_and_the_time_starts_over() {
    for (away, back) in [
        (
            CallEvent::Hold(CallHoldState::Local),
            CallEvent::Hold(CallHoldState::Active),
        ),
        (CallEvent::LobbyWait(true), CallEvent::LobbyWait(false)),
    ] {
        let mut meeting = Meeting::left_alone();
        assert!(meeting.asked_at(610).is_some());
        meeting.hears(away);
        assert_eq!(meeting.asked_at(620), None);
        assert_eq!(meeting.asked_at(9_000), None);
        meeting.hears(back);
        assert_eq!(meeting.asked_at(9_100), None);
        assert_eq!(meeting.asked_at(9_699), None);
        assert!(meeting.asked_at(9_700).is_some());
    }
}

/// The **Provider** says nothing about others in a 1:1.
#[test]
fn a_call_that_is_no_meeting_never_asks() {
    let mut meeting = Meeting::joined();
    meeting.tick(0);
    assert_eq!(meeting.asked_at(9_000), None);
    assert!(meeting.is_up());
}

#[test]
fn a_jitsi_meeting_asks_too() {
    let mut hub = connected_jitsi_call();
    let start = Instant::now();
    report_tiles(&mut hub, &[("b7c41d02", "Browser")]);
    hub.check_alone_in_meeting(start);
    report_tiles(&mut hub, &[]);
    hub.check_alone_in_meeting(start);
    hub.check_alone_in_meeting(start + Duration::from_secs(600));
    assert!(hub.call_alone_view().is_some());
}

#[gpui::test]
fn the_question_is_read_to_a_screen_reader(app: &mut gpui::TestAppContext) {
    use crate::spoken::heard::heard;
    let mut meeting = Meeting::left_alone();
    let question = meeting.asked_at(601).expect("question");
    meeting
        .hub
        .set_section(crate::controller::HubSection::Calls);
    let (_view, window) = crate::ui_settings::connect_form_tests::shell(app, meeting.hub);
    let said = heard(window);
    assert!(
        said.iter()
            .any(|control| control.role == gpui::Role::Status && control.name == question),
        "{said:#?}"
    );
}
