//! Pre-join meeting reminder scheduling with Work quiet-hours awareness.

use std::collections::HashSet;

use xbabel_core::{ContextKind, MeetingLink, RsvpStatus, UnifiedEvent};

/// Default pre-join notification lead time (5 minutes before start).
pub const PRE_JOIN_LEAD_SECS: i64 = 300;

/// Active daytime hours during which Work reminders are permitted when quiet hours are enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuietHoursWindow {
    pub enabled: bool,
    pub active_start_hour: u8,
    pub active_end_hour: u8,
}

impl QuietHoursWindow {
    /// Returns `true` when notifications for this context may fire at `local_hour` (0..=23).
    pub fn allows(self, local_hour: u8) -> bool {
        if !self.enabled {
            return true;
        }
        let hour = local_hour % 24;
        let start = self.active_start_hour % 24;
        let end = self.active_end_hour % 24;
        if start == end {
            return false;
        }
        if start < end {
            hour >= start && hour < end
        } else {
            hour >= start || hour < end
        }
    }

    pub fn allows_work(self, local_hour: u8) -> bool {
        self.allows(local_hour)
    }
}

/// Reminder payload ready for banner + desktop notification display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueReminder {
    pub event_id: String,
    pub title: String,
    pub context: ContextKind,
    pub start_epoch_secs: i64,
    pub seconds_until_start: i64,
    pub primary_link: Option<MeetingLink>,
}

/// Deduplicated in-memory pre-join reminder scheduler.
#[derive(Debug)]
pub struct ReminderScheduler {
    lead_secs: i64,
    notified_keys: HashSet<(String, i64)>,
    dismissed_ids: HashSet<String>,
}

impl Default for ReminderScheduler {
    fn default() -> Self {
        Self::new(PRE_JOIN_LEAD_SECS)
    }
}

impl ReminderScheduler {
    pub fn new(lead_secs: i64) -> Self {
        Self {
            lead_secs: lead_secs.max(1),
            notified_keys: HashSet::new(),
            dismissed_ids: HashSet::new(),
        }
    }

    /// Marks `event_id` as dismissed so the banner stays hidden until next session/reschedule.
    pub fn dismiss(&mut self, event_id: &str) {
        self.dismissed_ids.insert(event_id.to_string());
    }

    /// Evaluates upcoming `(event, context)` items using Work quiet hours only (legacy helper).
    pub fn poll(
        &mut self,
        events: &[(UnifiedEvent, ContextKind)],
        now_epoch_secs: i64,
        local_hour: u8,
        work_quiet_hours: QuietHoursWindow,
    ) -> Vec<DueReminder> {
        let disabled = QuietHoursWindow {
            enabled: false,
            active_start_hour: 0,
            active_end_hour: 24,
        };
        self.poll_with_quiet_hours(
            events,
            now_epoch_secs,
            local_hour,
            work_quiet_hours,
            disabled,
        )
    }

    /// Evaluates upcoming `(event, context)` items with independent Work and Personal quiet-hour windows.
    pub fn poll_with_quiet_hours(
        &mut self,
        events: &[(UnifiedEvent, ContextKind)],
        now_epoch_secs: i64,
        local_hour: u8,
        work_quiet: QuietHoursWindow,
        personal_quiet: QuietHoursWindow,
    ) -> Vec<DueReminder> {
        let mut due = Vec::new();
        for (event, context) in events {
            if event.all_day_date.is_some() || event.rsvp_status == Some(RsvpStatus::Declined) {
                continue;
            }
            let allowed = match context {
                ContextKind::Work => work_quiet.allows(local_hour),
                ContextKind::Personal => personal_quiet.allows(local_hour),
            };
            if !allowed {
                continue;
            }
            if self.dismissed_ids.contains(&event.id) {
                continue;
            }

            let until = event.start_epoch_secs - now_epoch_secs;
            if until < 0 || until > self.lead_secs {
                continue;
            }

            let key = (event.id.clone(), event.start_epoch_secs);
            if !self.notified_keys.insert(key) {
                continue;
            }

            due.push(DueReminder {
                event_id: event.id.clone(),
                title: event.title.clone(),
                context: *context,
                start_epoch_secs: event.start_epoch_secs,
                seconds_until_start: until,
                primary_link: event.meeting_links.first().cloned(),
            });
        }

        due.sort_by_key(|item| (item.start_epoch_secs, item.event_id.clone()));
        due
    }
}
