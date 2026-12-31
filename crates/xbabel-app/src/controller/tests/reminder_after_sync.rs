//! A reminder on screen follows its event through a calendar sync (hub-upstream-ui-ports 30).

use super::calendar_sync_removals::{TwoSourceHub, event_of, fetched, hub_with_two_sources};
use super::*;

const NOW: i64 = 1_800_000_000;
const SOON: i64 = NOW + 240;

/// The event «standup» of the first source, reminded of at `NOW`.
fn reminded() -> (TwoSourceHub, UnifiedEvent) {
    let mut desk = hub_with_two_sources();
    let mut event = event_of("a:standup", &[&desk.holidays, &desk.school], SOON);
    event.ical_uid = Some("Standup@example.com".into());
    let sync = fetched(vec![event.clone()], &[&desk.holidays, &desk.school]);
    desk.hub.apply_calendar_sync(sync, NOW).expect("sync");
    assert_eq!(desk.hub.poll_reminders(NOW, 12).len(), 1);
    (desk, event)
}

/// Sync `events`, answered by both sources, and look again ten seconds later.
fn after_sync(desk: &mut TwoSourceHub, events: Vec<UnifiedEvent>) -> Vec<DueReminder> {
    let sync = fetched(events, &[&desk.holidays, &desk.school]);
    desk.hub.apply_calendar_sync(sync, NOW + 10).expect("sync");
    desk.hub.poll_reminders(NOW + 10, 12)
}

fn shown(desk: &TwoSourceHub) -> Option<(&str, i64)> {
    let reminder = desk.hub.active_reminder()?;
    Some((reminder.title.as_str(), reminder.start_epoch_secs))
}

#[test]
fn the_reminder_of_a_deleted_event_is_gone_after_the_sync() {
    let (mut desk, _) = reminded();
    assert!(after_sync(&mut desk, Vec::new()).is_empty());
    assert_eq!(shown(&desk), None);
}

#[test]
fn a_declined_event_is_not_reminded_of_any_more() {
    let (mut desk, mut event) = reminded();
    event.rsvp_status = Some(RsvpStatus::Declined);
    assert!(after_sync(&mut desk, vec![event]).is_empty());
    assert_eq!(shown(&desk), None);
}

#[test]
fn a_moved_event_is_reminded_of_at_its_new_time_also_after_it_was_dismissed() {
    for dismissed in [false, true] {
        let (mut desk, mut event) = reminded();
        if dismissed {
            desk.hub.dismiss_reminder(&event.id);
        }
        event.start_epoch_secs = SOON + 1_800;
        event.end_epoch_secs = SOON + 5_400;
        assert!(after_sync(&mut desk, vec![event]).is_empty());
        assert_eq!(shown(&desk), None);

        assert_eq!(desk.hub.poll_reminders(SOON + 1_600, 12).len(), 1);
        assert_eq!(shown(&desk), Some(("Termin a:standup", SOON + 1_800)));
    }
}

#[test]
fn a_renamed_event_changes_its_reminder_and_does_not_ring_again() {
    let (mut desk, mut event) = reminded();
    event.title = "Planung".into();
    assert!(after_sync(&mut desk, vec![event]).is_empty());
    assert_eq!(shown(&desk), Some(("Planung", SOON)));
}

/// The first source fails, so the merged event comes back under the id of the second.
#[test]
fn a_source_that_fails_once_neither_removes_a_reminder_nor_brings_one_back() {
    for dismissed in [false, true] {
        let (mut desk, event) = reminded();
        if dismissed {
            desk.hub.dismiss_reminder(&event.id);
        }
        let mut copy = event.clone();
        copy.id = "b:standup".into();
        copy.source_ids = vec![desk.school.id.clone()];
        copy.source_accounts = vec![desk.school.account_id.clone()];
        let sync = fetched(vec![copy], &[&desk.school]);
        desk.hub.apply_calendar_sync(sync, NOW + 10).expect("sync");

        assert!(desk.hub.poll_reminders(NOW + 10, 12).is_empty());
        let expected = (!dismissed).then_some(("Termin a:standup", SOON));
        assert_eq!(shown(&desk), expected);
    }
}
