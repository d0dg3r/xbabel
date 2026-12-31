//! The **MeetingTimer** between engine and **Hub**.

use super::*;

/// What the **Hub** shows of the engine's timer. A cancelled timer is none.
pub(super) fn hub_timer(timer: &calling::MeetingTimerState, now_ms: i64) -> Option<MeetingTimer> {
    timer.is_active().then(|| MeetingTimer {
        running: timer.status == calling::TimerStatus::InProgress,
        total_ms: timer.original_duration_ms,
        left_ms: timer.remaining_ms(now_ms),
        as_of_ms: now_ms,
    })
}

/// Teams lets organizers and presenters of a meeting change its timer.
pub fn may_run_timer(roster: &[calling::RosterEntry], own_mri: &str) -> bool {
    roster.iter().any(|entry| {
        entry.mri == own_mri
            && !entry.in_lobby
            && (entry.organizer
                || matches!(
                    entry.role,
                    Some(calling::MeetingRole::Organizer | calling::MeetingRole::Presenter)
                ))
    })
}
