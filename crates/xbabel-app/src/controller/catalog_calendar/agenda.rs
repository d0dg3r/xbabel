//! View data of the calendar agenda: **UnifiedEvent**s grouped under one localized date
//! heading per local day, in time order, from the anchor day on. The shell renders it in
//! `ui_calendar/grids.rs`.

use super::*;

/// One agenda row: the **UnifiedEvent** and its time, no source count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaRow {
    pub event_id: String,
    pub title: String,
    pub time_label: String,
    /// The join action of the first meeting link, `None` without one.
    pub join: Option<AgendaJoin>,
}

/// Join action of an agenda row: an icon button with the meeting platform logo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaJoin {
    pub platform: MeetingPlatform,
    /// «Teams», «Zoom», …: names the platform the logo stands for.
    pub platform_label: &'static str,
    /// «Beitreten» / «Join».
    pub tooltip: &'static str,
}

/// One local day of the agenda under its date heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaDay {
    pub date: NaiveDate,
    /// «Mittwoch, 9. Dezember» / «Wednesday, December 9».
    pub heading: String,
    pub rows: Vec<AgendaRow>,
}

impl HubController {
    /// Agenda view data: visible **UnifiedEvent**s from the anchor day on, grouped by local
    /// day in time order (all-day first). An event that began before the anchor day sits
    /// under the anchor day.
    pub fn calendar_agenda(&self) -> Vec<AgendaDay> {
        let anchor = self.anchor_date;
        let mut keyed: Vec<(NaiveDate, &UnifiedEvent)> = self
            .calendar_events()
            .into_iter()
            .filter(|ev| agenda_last_day(ev).is_some_and(|last| last >= anchor))
            .filter_map(|ev| event_local_date(ev).map(|day| (day.max(anchor), ev)))
            .collect();
        keyed.sort_by(|(left_day, left), (right_day, right)| {
            left_day
                .cmp(right_day)
                .then_with(|| {
                    right
                        .all_day_date
                        .is_some()
                        .cmp(&left.all_day_date.is_some())
                })
                .then_with(|| left.start_epoch_secs.cmp(&right.start_epoch_secs))
                .then_with(|| left.title.cmp(&right.title))
        });
        let mut days: Vec<AgendaDay> = Vec::new();
        for (date, ev) in keyed {
            let row = self.agenda_row(ev);
            match days.last_mut() {
                Some(day) if day.date == date => day.rows.push(row),
                _ => days.push(AgendaDay {
                    date,
                    heading: self.calendar_agenda_day_heading(date),
                    rows: vec![row],
                }),
            }
        }
        days
    }

    /// Localized date heading of one local day: «Mittwoch, 9. Dezember» /
    /// «Wednesday, December 9».
    pub fn calendar_agenda_day_heading(&self, date: NaiveDate) -> String {
        let weekday_index = date.weekday().num_days_from_monday() as usize;
        let month = self.calendar_month_name(date.month());
        match self.interface_language {
            InterfaceLanguage::German => {
                let weekday = [
                    "Montag",
                    "Dienstag",
                    "Mittwoch",
                    "Donnerstag",
                    "Freitag",
                    "Samstag",
                    "Sonntag",
                ][weekday_index];
                format!("{weekday}, {}. {month}", date.day())
            }
            InterfaceLanguage::English => {
                let weekday = [
                    "Monday",
                    "Tuesday",
                    "Wednesday",
                    "Thursday",
                    "Friday",
                    "Saturday",
                    "Sunday",
                ][weekday_index];
                format!("{weekday}, {month} {}", date.day())
            }
        }
    }

    fn agenda_row(&self, ev: &UnifiedEvent) -> AgendaRow {
        let time_label = if ev.all_day_date.is_some() {
            self.calendar_all_day_word().to_string()
        } else {
            let clock = |secs: i64| {
                DateTime::from_timestamp(secs, 0)
                    .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
                    .unwrap_or_default()
            };
            format!(
                "{}–{}",
                clock(ev.start_epoch_secs),
                clock(ev.end_epoch_secs)
            )
        };
        AgendaRow {
            event_id: ev.id.clone(),
            title: ev.title.clone(),
            time_label,
            join: ev.meeting_links.first().map(|link| AgendaJoin {
                platform: link.platform,
                platform_label: meeting_platform_label(link.platform),
                tooltip: self.phrase("Beitreten", "Join"),
            }),
        }
    }
}

/// Last local day the **UnifiedEvent** covers (an all-day end date is exclusive).
fn agenda_last_day(ev: &UnifiedEvent) -> Option<NaiveDate> {
    if let Some(day_str) = &ev.all_day_date {
        let start = NaiveDate::parse_from_str(day_str, "%Y-%m-%d").ok()?;
        let end = ev
            .all_day_end_date
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .unwrap_or_else(|| start + Duration::days(1));
        return Some((end - Duration::days(1)).max(start));
    }
    DateTime::from_timestamp(ev.end_epoch_secs.max(ev.start_epoch_secs), 0)
        .map(|dt| dt.with_timezone(&Local).date_naive())
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn hub_in(language: &str) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language(language);
        hub.set_calendar_view(CalendarView::Agenda);
        hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 9).expect("date"));
        hub
    }

    fn timed(id: &str, day: u32, hour: u32) -> UnifiedEvent {
        let start = Local
            .with_ymd_and_hms(2026, 12, day, hour, 0, 0)
            .single()
            .expect("local start");
        UnifiedEvent {
            id: id.into(),
            title: id.into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 1800,
            ..UnifiedEvent::default()
        }
    }

    fn day_ids(hub: &HubController) -> Vec<(NaiveDate, Vec<String>)> {
        hub.calendar_agenda()
            .into_iter()
            .map(|day| {
                (
                    day.date,
                    day.rows.into_iter().map(|row| row.event_id).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn agenda_groups_events_by_local_day_in_time_order() {
        let mut hub = hub_in("de");
        hub.cached_events.push(timed("thu-late", 10, 15));
        hub.cached_events.push(timed("wed-late", 9, 14));
        hub.cached_events.push(timed("thu-early", 10, 8));
        hub.cached_events.push(timed("wed-early", 9, 9));
        let date = |d| NaiveDate::from_ymd_opt(2026, 12, d).expect("date");
        assert_eq!(
            day_ids(&hub),
            vec![
                (date(9), vec!["wed-early".into(), "wed-late".into()]),
                (date(10), vec!["thu-early".into(), "thu-late".into()]),
            ]
        );
    }

    #[test]
    fn agenda_day_carries_a_localized_date_heading() {
        let mut hub = hub_in("de");
        hub.cached_events.push(timed("standup", 9, 9));
        let heading = |hub: &HubController| hub.calendar_agenda()[0].heading.clone();
        assert_eq!(heading(&hub), "Mittwoch, 9. Dezember");
        hub.resolve_interface_language("en");
        assert_eq!(heading(&hub), "Wednesday, December 9");
    }

    #[test]
    fn agenda_row_meta_is_the_time_without_a_source_count() {
        let mut hub = hub_in("en");
        hub.cached_events.push(UnifiedEvent {
            source_accounts: vec![
                AccountId("teams:org:4".into()),
                AccountId("ics:feed:1".into()),
            ],
            ..timed("standup", 9, 9)
        });
        let row = hub.calendar_agenda()[0].rows[0].clone();
        assert_eq!(row.time_label, "09:00–09:30");
    }

    #[test]
    fn agenda_join_names_the_meeting_platform_with_a_localized_tooltip() {
        let mut hub = hub_in("de");
        hub.cached_events.push(UnifiedEvent {
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/room".into(),
            }],
            ..timed("standup", 9, 9)
        });
        let join = |hub: &HubController| hub.calendar_agenda()[0].rows[0].join.clone();
        assert_eq!(
            join(&hub),
            Some(AgendaJoin {
                platform: MeetingPlatform::Teams,
                platform_label: "Teams",
                tooltip: "Beitreten",
            })
        );
        hub.resolve_interface_language("en");
        assert_eq!(join(&hub).map(|join| join.tooltip), Some("Join"));
    }
}
