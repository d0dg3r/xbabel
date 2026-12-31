//! The **MeetingTimer** between engine and **Hub** (teams-engine-upstream-wave-3 ticket 12).

use xbabel_core::{CallCommand, CallEvent};
use xbabel_teams::org_call::{map_call_update, may_run_timer, to_calling_command};
use xbabel_teams::teams_engine::calling::{
    self, CallUpdate, MeetingRole, MeetingTimerAction, MeetingTimerState, RosterEntry, TimerStatus,
};

#[test]
fn a_running_timer_reaches_the_hub_and_a_cancelled_one_is_none() {
    let now = calling::now_epoch_ms();
    let mut running = MeetingTimerState::default();
    running.status = TimerStatus::InProgress;
    running.original_duration_ms = 300_000;
    running.remaining_duration_ms = 300_000;
    running.last_edit_time_ms = Some(now - 10_000);
    let events = map_call_update(CallUpdate::MeetingTimer(running));
    let [CallEvent::MeetingTimer(Some(timer))] = events[..] else {
        panic!("{events:?}");
    };
    assert!(timer.running);
    assert_eq!(timer.total_ms, 300_000);
    // The engine reads the clock on its own, a moment after `now`.
    let left = timer.left_at(now);
    assert!((289_000..=291_000).contains(&left), "{left}");

    assert_eq!(
        map_call_update(CallUpdate::MeetingTimer(MeetingTimerState::default())),
        [CallEvent::MeetingTimer(None)]
    );
}

#[test]
fn start_and_cancel_reach_the_engine() {
    let sent = |command: CallCommand| to_calling_command(&command);
    assert_eq!(
        sent(CallCommand::StartMeetingTimer(300_000)),
        Some(calling::CallCommand::MeetingTimer(
            MeetingTimerAction::Start {
                duration_ms: 300_000
            }
        ))
    );
    assert_eq!(
        sent(CallCommand::CancelMeetingTimer),
        Some(calling::CallCommand::MeetingTimer(
            MeetingTimerAction::Cancel
        ))
    );
}

#[test]
fn only_an_organizer_or_presenter_in_the_meeting_may_run_the_timer() {
    let may = |mri: &str, role, in_lobby| {
        let entry = RosterEntry {
            mri: mri.into(),
            role,
            in_lobby,
            ..RosterEntry::default()
        };
        may_run_timer(&[entry], "8:orgid:me")
    };
    assert!(may("8:orgid:me", Some(MeetingRole::Presenter), false));
    assert!(may("8:orgid:me", Some(MeetingRole::Organizer), false));
    assert!(!may("8:orgid:me", Some(MeetingRole::Attendee), false));
    assert!(!may("8:orgid:me", None, false));
    assert!(!may("8:orgid:me", Some(MeetingRole::Presenter), true));
    assert!(!may("8:orgid:ada", Some(MeetingRole::Presenter), false));
}
