use super::*;

/// One row of the **Today** local-day agenda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayAgendaRow {
    pub time_label: String,
    pub title: String,
    pub source_color_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayUnreadColumn {
    pub rows: Vec<TodayUnreadRow>,
    pub show_all_chats: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayUnreadRow {
    pub conversation_id: String,
    pub title: String,
    pub account_badge: String,
    pub unread_count: u32,
    pub latest_line: String,
}

impl HubController {
    /// UnifiedEvents on the local calendar day of `now`, in the active Context.
    pub fn today_agenda(&self, now: DateTime<Local>) -> Vec<TodayAgendaRow> {
        let day = now.date_naive();
        let mut events: Vec<&UnifiedEvent> = self
            .visible_events()
            .into_iter()
            .filter(|ev| event_on_local_day(ev, day))
            .collect();
        events.sort_by(|left, right| {
            let left_all_day = left.all_day_date.is_some();
            let right_all_day = right.all_day_date.is_some();
            right_all_day.cmp(&left_all_day).then_with(|| {
                if left_all_day && right_all_day {
                    left.title.cmp(&right.title)
                } else {
                    left.start_epoch_secs
                        .cmp(&right.start_epoch_secs)
                        .then_with(|| left.title.cmp(&right.title))
                }
            })
        });
        events
            .into_iter()
            .map(|ev| TodayAgendaRow {
                time_label: agenda_time_label(ev),
                title: ev.title.clone(),
                source_color_hex: self.first_source_color(ev),
            })
            .collect()
    }

    fn first_source_color(&self, ev: &UnifiedEvent) -> String {
        let Some(source_id) = ev.source_ids.first() else {
            return String::new();
        };
        self.config
            .calendar_sources
            .iter()
            .find(|source| source.id == *source_id)
            .map(|source| source.color_hex.clone())
            .unwrap_or_default()
    }

    pub fn today_unread_column(&self) -> TodayUnreadColumn {
        let unread: Vec<&ConversationSummary> = self
            .visible_conversations()
            .into_iter()
            .filter(|chat| chat.unread_count > 0)
            .collect();
        let show_all_chats = unread.len() > 5;
        let rows = unread
            .into_iter()
            .take(5)
            .map(|chat| TodayUnreadRow {
                conversation_id: chat.id.clone(),
                title: chat.title.clone(),
                account_badge: self.account_display_name(&chat.account_id),
                unread_count: chat.unread_count,
                latest_line: chat.latest_line.clone(),
            })
            .collect();
        TodayUnreadColumn {
            rows,
            show_all_chats,
        }
    }

    pub fn open_today_all_chats(&mut self) {
        self.section = HubSection::Chats;
    }

    pub fn open_today_unread(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.open_conversation(conversation_id)?;
        self.section = HubSection::Chats;
        Ok(())
    }
}

fn agenda_time_label(ev: &UnifiedEvent) -> String {
    if ev.all_day_date.is_some() {
        return "ganztägig".to_string();
    }
    let start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_default();
    let end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_default();
    format!("{start}–{end}")
}

/// Same local calendar date the calendar grid uses (`chrono` Local).
fn event_on_local_day(ev: &UnifiedEvent, day: NaiveDate) -> bool {
    if let Some(day_str) = &ev.all_day_date
        && let Ok(start_d) = NaiveDate::parse_from_str(day_str, "%Y-%m-%d")
    {
        let end_d = ev
            .all_day_end_date
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .unwrap_or_else(|| start_d + Duration::days(1));
        return day >= start_d && day < end_d;
    }

    let local_start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).date_naive());
    let local_end = DateTime::from_timestamp(ev.end_epoch_secs.max(ev.start_epoch_secs), 0)
        .map(|dt| dt.with_timezone(&Local).date_naive());
    match (local_start, local_end) {
        (Some(start), Some(end)) => day >= start && day <= end,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn empty_local_day_reports_an_empty_agenda() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("local noon");
        let tomorrow = now.date_naive() + Duration::days(1);
        let start = tomorrow
            .and_hms_opt(9, 0, 0)
            .expect("tomorrow morning")
            .and_local_timezone(Local)
            .single()
            .expect("tomorrow start");
        hub.cached_events.push(UnifiedEvent {
            id: "tomorrow".into(),
            title: "Morgen".into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 3600,
            source_accounts: Vec::new(),
            ..UnifiedEvent::default()
        });

        assert!(hub.today_agenda(now).is_empty());
    }

    #[test]
    fn ended_unified_event_stays_on_the_local_day_agenda() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 15, 0, 0)
            .single()
            .expect("now");
        let start = Local
            .with_ymd_and_hms(2026, 6, 15, 8, 0, 0)
            .single()
            .expect("start");
        let end = Local
            .with_ymd_and_hms(2026, 6, 15, 9, 0, 0)
            .single()
            .expect("end");
        hub.cached_events.push(UnifiedEvent {
            id: "past".into(),
            title: "Review".into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: end.timestamp(),
            ..UnifiedEvent::default()
        });

        let titles: Vec<String> = hub
            .today_agenda(now)
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(titles, vec!["Review".to_string()]);
    }

    #[test]
    fn agenda_lists_only_the_local_day_in_the_active_context() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");

        push_timed(&mut hub, "arbeit", "Arbeit", (2026, 6, 15, 9, 0), "work");
        push_timed(&mut hub, "privat", "Privat", (2026, 6, 15, 10, 0), "personal");
        push_timed(&mut hub, "morgen", "Morgen", (2026, 6, 16, 9, 0), "work");
        push_timed(&mut hub, "gestern", "Gestern", (2026, 6, 14, 9, 0), "work");
        hub.cached_events.push(UnifiedEvent {
            id: "block".into(),
            title: "Block".into(),
            all_day_date: Some("2026-06-15".into()),
            all_day_end_date: Some("2026-06-16".into()),
            source_accounts: vec![AccountId("work".into())],
            ..UnifiedEvent::default()
        });
        hub.cached_events.push(UnifiedEvent {
            id: "spanne".into(),
            title: "Spanne".into(),
            all_day_date: Some("2026-06-14".into()),
            all_day_end_date: Some("2026-06-16".into()),
            source_accounts: vec![AccountId("work".into())],
            ..UnifiedEvent::default()
        });
        hub.cached_events.push(UnifiedEvent {
            id: "frei".into(),
            title: "Frei".into(),
            all_day_date: Some("2026-06-14".into()),
            all_day_end_date: Some("2026-06-15".into()),
            source_accounts: vec![AccountId("work".into())],
            ..UnifiedEvent::default()
        });

        let mut titles: Vec<String> = hub
            .today_agenda(now)
            .into_iter()
            .map(|row| row.title)
            .collect();
        titles.sort();
        assert_eq!(
            titles,
            vec![
                "Arbeit".to_string(),
                "Block".to_string(),
                "Spanne".to_string()
            ]
        );
    }

    #[test]
    fn agenda_orders_all_day_by_title_then_timed_by_start() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 16, 0, 0)
            .single()
            .expect("now");
        hub.cached_events
            .push(timed_event("mittag", "Mittag", 14, 0));
        hub.cached_events.push(all_day_event("zebra", "Zebra"));
        hub.cached_events
            .push(timed_event("zweite", "Zweite", 9, 0));
        hub.cached_events.push(all_day_event("alpha", "Alpha"));
        hub.cached_events.push(timed_event("erste", "Erste", 9, 0));

        let titles: Vec<String> = hub
            .today_agenda(now)
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(
            titles,
            vec![
                "Alpha".to_string(),
                "Zebra".to_string(),
                "Erste".to_string(),
                "Zweite".to_string(),
                "Mittag".to_string()
            ]
        );
    }

    #[test]
    fn agenda_row_exposes_time_or_all_day_title_and_first_source_color() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                source("gold", "work", ContextKind::Work, "#F5C542"),
                source("teal", "work", ContextKind::Work, "#2DD4BF"),
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        let mut planung = timed_event("planung", "Planung", 9, 0);
        planung.source_ids = vec!["teal".into(), "gold".into()];
        planung.source_accounts = vec![AccountId("work".into())];
        hub.cached_events.push(planung);
        let mut feiertag = all_day_event("feiertag", "Feiertag");
        feiertag.source_ids = vec!["gold".into()];
        feiertag.source_accounts = vec![AccountId("work".into())];
        hub.cached_events.push(feiertag);

        let agenda = hub.today_agenda(now);
        let planung = agenda
            .iter()
            .find(|row| row.title == "Planung")
            .expect("planung");
        assert_eq!(planung.time_label, "09:00–10:00");
        assert_eq!(planung.source_color_hex, "#2DD4BF");
        let feiertag = agenda
            .iter()
            .find(|row| row.title == "Feiertag")
            .expect("feiertag");
        assert_eq!(feiertag.time_label, "ganztägig");
        assert_eq!(feiertag.source_color_hex, "#F5C542");
    }

    #[test]
    fn later_now_on_the_next_local_date_replaces_the_agenda() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_on("montag", "Montag", 2026, 6, 15, 10, 0));
        hub.cached_events
            .push(timed_on("dienstag", "Dienstag", 2026, 6, 16, 10, 0));
        let monday = Local
            .with_ymd_and_hms(2026, 6, 15, 23, 30, 0)
            .single()
            .expect("monday");
        let tuesday = Local
            .with_ymd_and_hms(2026, 6, 16, 0, 30, 0)
            .single()
            .expect("tuesday");

        let monday_titles = titles_at(&hub, monday);
        let tuesday_titles = titles_at(&hub, tuesday);
        assert_eq!(monday_titles, vec!["Montag".to_string()]);
        assert_eq!(tuesday_titles, vec!["Dienstag".to_string()]);
    }

    fn titles_at(hub: &HubController, now: DateTime<Local>) -> Vec<String> {
        hub.today_agenda(now)
            .into_iter()
            .map(|row| row.title)
            .collect()
    }

    fn timed_on(
        id: &str,
        title: &str,
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
    ) -> UnifiedEvent {
        let start = Local
            .with_ymd_and_hms(year, month, day, hour, minute, 0)
            .single()
            .expect("local start");
        UnifiedEvent {
            id: id.into(),
            title: title.into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 3600,
            ..UnifiedEvent::default()
        }
    }

    fn source(
        id: &str,
        account: &str,
        context: ContextKind,
        color_hex: &str,
    ) -> CalendarSourceConfig {
        CalendarSourceConfig {
            id: id.into(),
            account_id: AccountId(account.into()),
            kind: CalendarSourceKind::IcsFeed,
            context,
            name: id.into(),
            color_hex: color_hex.into(),
            enabled: true,
            writable: false,
            url: String::new(),
            username: None,
        }
    }

    fn push_timed(
        hub: &mut HubController,
        id: &str,
        title: &str,
        at: (i32, u32, u32, u32, u32),
        account: &str,
    ) {
        let (year, month, day, hour, minute) = at;
        let start = Local
            .with_ymd_and_hms(year, month, day, hour, minute, 0)
            .single()
            .expect("local start");
        hub.cached_events.push(UnifiedEvent {
            id: id.into(),
            title: title.into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 3600,
            source_accounts: vec![AccountId(account.into())],
            ..UnifiedEvent::default()
        });
    }

    fn timed_event(id: &str, title: &str, hour: u32, minute: u32) -> UnifiedEvent {
        let start = Local
            .with_ymd_and_hms(2026, 6, 15, hour, minute, 0)
            .single()
            .expect("local start");
        UnifiedEvent {
            id: id.into(),
            title: title.into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 3600,
            ..UnifiedEvent::default()
        }
    }

    fn all_day_event(id: &str, title: &str) -> UnifiedEvent {
        UnifiedEvent {
            id: id.into(),
            title: title.into(),
            all_day_date: Some("2026-06-15".into()),
            ..UnifiedEvent::default()
        }
    }
}
