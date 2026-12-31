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

/// The names an event goes by. A merged event takes the id of whichever source answered first;
/// its iCalUID stays.
fn names(event: &UnifiedEvent) -> impl Iterator<Item = String> {
    let uid = event.ical_uid.as_deref().map(str::trim).unwrap_or_default();
    let uid = (!uid.is_empty()).then(|| format!("uid:{}", uid.to_ascii_lowercase()));
    [Some(event.id.clone()), uid].into_iter().flatten()
}

/// Whether the event is one to be reminded of at all.
fn is_reminded_of(event: &UnifiedEvent) -> bool {
    event.all_day_date.is_none() && event.rsvp_status != Some(RsvpStatus::Declined)
}

/// Reminder payload ready for banner + desktop notification display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueReminder {
    pub event_id: String,
    /// All names of the event, to find it again after a sync.
    names: Vec<String>,
    pub title: String,
    pub context: ContextKind,
    pub start_epoch_secs: i64,
    pub seconds_until_start: i64,
    pub primary_link: Option<MeetingLink>,
}

impl DueReminder {
    /// Take over what a sync changed. `false` once the event is gone, declined or at another
    /// time: a moved event gets a reminder of its own.
    pub fn follow<'a>(&mut self, events: impl IntoIterator<Item = &'a UnifiedEvent>) -> bool {
        let same = events.into_iter().find(|event| {
            event.start_epoch_secs == self.start_epoch_secs
                && is_reminded_of(event)
                && names(event).any(|name| self.names.contains(&name))
        });
        let Some(event) = same else {
            return false;
        };
        self.event_id = event.id.clone();
        self.names = names(event).collect();
        self.title = event.title.clone();
        self.primary_link = event.meeting_links.first().cloned();
        true
    }
}

/// Deduplicated in-memory pre-join reminder scheduler.
#[derive(Debug)]
pub struct ReminderScheduler {
    lead_secs: i64,
    notified_keys: HashSet<(String, i64)>,
    dismissed_keys: HashSet<(String, i64)>,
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
            dismissed_keys: HashSet::new(),
        }
    }

    /// No more reminder of `event` in this session, unless it moves to another time.
    pub fn dismiss(&mut self, event: &UnifiedEvent) {
        let start = event.start_epoch_secs;
        self.dismissed_keys
            .extend(names(event).map(|name| (name, start)));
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
            if !is_reminded_of(event) {
                continue;
            }
            let allowed = match context {
                ContextKind::Work => work_quiet.allows(local_hour),
                ContextKind::Personal => personal_quiet.allows(local_hour),
            };
            if !allowed {
                continue;
            }
            let keys: Vec<(String, i64)> = names(event)
                .map(|name| (name, event.start_epoch_secs))
                .collect();
            if keys.iter().any(|key| self.dismissed_keys.contains(key)) {
                continue;
            }

            let until = event.start_epoch_secs - now_epoch_secs;
            if until < 0 || until > self.lead_secs {
                continue;
            }

            let known = keys.iter().any(|key| self.notified_keys.contains(key));
            self.notified_keys.extend(keys);
            if known {
                continue;
            }

            due.push(DueReminder {
                event_id: event.id.clone(),
                names: names(event).collect(),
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
