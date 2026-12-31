use crate::controller::HubController;
use crate::controller::call_volume::tests::hub_in_org_1_1;
use xbabel_core::{AccountId, CallEvent, CallState, InterfaceLanguage, MeetingTimer};

const NOW: i64 = 1_800_000_000_000;

fn tell(hub: &mut HubController, org: &AccountId, timer: Option<MeetingTimer>) {
    hub.apply_call_event(org.clone(), CallEvent::MeetingTimer(timer));
}

fn five_minutes(running: bool) -> Option<MeetingTimer> {
    Some(MeetingTimer {
        running,
        total_ms: 300_000,
        left_ms: 300_000,
        as_of_ms: NOW,
    })
}

fn time(hub: &HubController, after_ms: i64) -> Option<String> {
    hub.call_timer_view(NOW + after_ms)?.time
}

#[test]
fn a_running_timer_counts_down_for_everybody_and_runs_over() {
    let (mut hub, org, _) = hub_in_org_1_1();
    assert_eq!(hub.call_timer_view(NOW), None);

    tell(&mut hub, &org, five_minutes(true));
    assert_eq!(time(&hub, 0).as_deref(), Some("05:00"));
    assert_eq!(time(&hub, 1_500).as_deref(), Some("04:59"));
    assert_eq!(time(&hub, 362_000).as_deref(), Some("+01:02"));
    let view = hub.call_timer_view(NOW + 362_000).expect("timer");
    assert!(view.over);
    // Only organizers and presenters change it.
    assert_eq!((view.cancel_label, view.choices.len()), (None, 0));

    tell(&mut hub, &org, five_minutes(false));
    assert_eq!(time(&hub, 60_000).as_deref(), Some("05:00"));
    assert!(hub.call_timer_view(NOW).expect("timer").paused.is_some());

    tell(&mut hub, &org, None);
    assert_eq!(hub.call_timer_view(NOW), None);
}

#[test]
fn an_organizer_starts_and_cancels_a_timer() {
    let (mut hub, org, log) = hub_in_org_1_1();
    let sent = || {
        let log = log.borrow();
        let timer = log.iter().filter(|line| line.starts_with("meeting-timer"));
        timer.cloned().collect::<Vec<_>>()
    };
    hub.start_call_timer(5).expect("nothing to do");
    assert!(sent().is_empty());

    hub.apply_call_event(org.clone(), CallEvent::MayRunMeetingTimer(true));
    let view = hub.call_timer_view(NOW).expect("choices");
    assert_eq!((view.time, view.cancel_label), (None, None));
    assert_eq!(view.choices[1].0, 5);
    hub.start_call_timer(5).expect("start");

    tell(&mut hub, &org, five_minutes(true));
    let view = hub.call_timer_view(NOW).expect("timer");
    assert!(view.cancel_label.is_some() && view.choices.is_empty());
    hub.cancel_call_timer().expect("cancel");
    assert_eq!(sent(), ["meeting-timer:300000", "meeting-timer:cancel"]);
}

#[test]
fn a_refused_change_is_said_until_the_next_one_and_the_call_end_forgets_the_timer() {
    let (mut hub, org, _) = hub_in_org_1_1();
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    hub.apply_call_event(org.clone(), CallEvent::MayRunMeetingTimer(true));
    hub.apply_call_event(
        org.clone(),
        CallEvent::Notice("calls.notice.meeting_timer_failed".into()),
    );
    let failure = |hub: &HubController| hub.call_timer_view(NOW).expect("view").failure;
    assert_eq!(failure(&hub), Some("The timer could not be changed"));
    hub.start_call_timer(1).expect("start");
    assert_eq!(failure(&hub), None);

    tell(&mut hub, &org, five_minutes(true));
    hub.apply_call_event(org, CallEvent::State(CallState::Ended));
    assert_eq!(hub.call_timer_view(NOW), None);
}
