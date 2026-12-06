use super::*;
use chrono::Timelike;

impl HubController {
    /// Calendar section title in the active **InterfaceLanguage**.
    pub fn calendar_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Unified Kalender",
            InterfaceLanguage::English => "Unified Calendar",
        }
    }

    /// Empty **Today** agenda in the active **InterfaceLanguage**.
    pub fn today_day_is_free(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Der Tag ist frei",
            InterfaceLanguage::English => "The day is free",
        }
    }

    fn phrase(&self, german: &'static str, english: &'static str) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => german,
            InterfaceLanguage::English => english,
        }
    }

    pub fn today_heading(&self) -> &'static str {
        self.phrase("Heute", "Today")
    }

    pub fn today_nothing_to_join(&self) -> &'static str {
        self.phrase("Nichts zum Beitreten", "Nothing to join")
    }

    pub fn today_nothing_unread(&self) -> &'static str {
        self.phrase("Nichts ungelesen", "Nothing unread")
    }

    pub fn today_unread_heading(&self) -> &'static str {
        self.phrase("Ungelesen", "Unread")
    }

    pub fn today_all_chats(&self) -> &'static str {
        self.phrase("Alle Chats", "All Chats")
    }

    pub fn today_drafts_heading(&self) -> &'static str {
        self.phrase("Babelfish Entwürfe", "Babelfish Drafts")
    }

    pub fn today_open_drafts(&self) -> &'static str {
        self.phrase("Entwürfe öffnen", "Open Drafts")
    }

    pub fn today_back_to_agenda(&self) -> &'static str {
        self.phrase("Zur Agenda", "Back to the agenda")
    }

    pub fn today_all_day(&self) -> &'static str {
        self.phrase("ganztägig", "all day")
    }

    pub fn today_now_badge(&self) -> &'static str {
        self.phrase("Jetzt", "Now")
    }

    pub fn today_agenda_heading(&self) -> &'static str {
        self.phrase("Agenda", "Agenda")
    }

    pub fn today_agenda_count_label(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                if count == 1 {
                    "1 Termin".to_string()
                } else {
                    format!("{count} Termine")
                }
            }
            InterfaceLanguage::English => {
                if count == 1 {
                    "1 event".to_string()
                } else {
                    format!("{count} events")
                }
            }
        }
    }

    pub fn calendar_jump_today(&self) -> &'static str {
        self.phrase("Heute", "Today")
    }

    pub fn calendar_new_event(&self) -> &'static str {
        self.phrase("+ Neuer Termin", "+ New event")
    }

    pub fn calendar_sync_idle(&self) -> &'static str {
        self.phrase("Jetzt syncen", "Sync now")
    }

    pub fn calendar_sync_busy(&self) -> &'static str {
        self.phrase("Sync…", "Syncing…")
    }

    pub fn calendar_view_day(&self) -> &'static str {
        self.phrase("1 Tag", "1 Day")
    }

    pub fn calendar_view_week(&self) -> &'static str {
        self.phrase("2 Woche", "2 Week")
    }

    pub fn calendar_view_month(&self) -> &'static str {
        self.phrase("3 Monat", "3 Month")
    }

    pub fn calendar_view_agenda(&self) -> &'static str {
        self.phrase("4 Agenda", "4 Agenda")
    }

    pub fn calendar_empty_title(&self) -> &'static str {
        self.phrase(
            "Noch keine Termine im lokalen Cache",
            "No events in the local cache yet",
        )
    }

    pub fn calendar_empty_hint(&self) -> &'static str {
        self.phrase("Verbinde unter Accounts & Einstellungen deinen Apple iCloud-, Nextcloud-, CalDAV- oder ICS-Kalender.", "Connect your Apple iCloud, Nextcloud, CalDAV, or ICS calendar under Accounts & Settings.")
    }

    pub fn calendar_connect(&self) -> &'static str {
        self.phrase("Kalender verbinden", "Connect a calendar")
    }

    pub fn calendar_title_placeholder(&self) -> &'static str {
        self.phrase("Termin-Titel", "Event title")
    }

    pub fn calendar_location_placeholder(&self) -> &'static str {
        self.phrase("Ort / Raum (optional)", "Location / room (optional)")
    }

    pub fn calendar_editor_new(&self) -> &'static str {
        self.phrase("Neuer Termin", "New event")
    }

    pub fn calendar_editor_edit(&self) -> &'static str {
        self.phrase("Termin bearbeiten", "Edit event")
    }

    pub fn calendar_cancel(&self) -> &'static str {
        self.phrase("Abbrechen", "Cancel")
    }

    pub fn calendar_repeat_label(&self) -> &'static str {
        self.phrase("Wiederholung:", "Repeat:")
    }

    pub fn calendar_repeat_none(&self) -> &'static str {
        self.phrase("Keine", "None")
    }

    pub fn calendar_repeat_daily(&self) -> &'static str {
        self.phrase("Täglich", "Daily")
    }

    pub fn calendar_repeat_weekly(&self) -> &'static str {
        self.phrase("Wöchentlich", "Weekly")
    }

    pub fn calendar_repeat_monthly(&self) -> &'static str {
        self.phrase("Monatlich", "Monthly")
    }

    pub fn calendar_online_meeting(&self) -> &'static str {
        self.phrase("Online-Meeting:", "Online meeting:")
    }

    pub fn calendar_link_none(&self) -> &'static str {
        self.phrase("Kein Link", "No link")
    }

    pub fn calendar_link_jitsi(&self) -> &'static str {
        self.phrase("Jitsi-Raum", "Jitsi room")
    }

    pub fn calendar_link_google_meet(&self) -> &'static str {
        self.phrase("Google Meet", "Google Meet")
    }

    pub fn calendar_link_teams(&self) -> &'static str {
        self.phrase("Teams-Meeting", "Teams meeting")
    }

    pub fn calendar_link_custom(&self) -> &'static str {
        self.phrase("Eigene URL", "Custom URL")
    }

    pub fn calendar_extra_calendars(&self) -> &'static str {
        self.phrase("Zusätzliche Zielkalender:", "Additional calendars:")
    }

    pub fn calendar_save(&self) -> &'static str {
        self.phrase("Termin speichern", "Save event")
    }

    pub fn calendar_title_required(&self) -> &'static str {
        self.phrase(
            "Bitte einen Termin-Titel eingeben.",
            "Enter an event title.",
        )
    }

    pub fn calendar_date_invalid(&self) -> &'static str {
        self.phrase(
            "Datum bitte im Format YYYY-MM-DD eingeben.",
            "Enter the date as YYYY-MM-DD.",
        )
    }

    pub fn calendar_start_invalid(&self) -> &'static str {
        self.phrase(
            "Startzeit bitte im Format HH:MM eingeben.",
            "Enter the start time as HH:MM.",
        )
    }

    pub fn calendar_end_invalid(&self) -> &'static str {
        self.phrase(
            "Endzeit bitte im Format HH:MM eingeben.",
            "Enter the end time as HH:MM.",
        )
    }

    pub fn calendar_join_now(&self) -> &'static str {
        self.phrase("Jetzt beitreten", "Join now")
    }

    pub fn calendar_dismiss(&self) -> &'static str {
        self.phrase("Ausblenden", "Dismiss")
    }

    pub fn calendar_status_read_only(&self) -> &'static str {
        self.phrase("Status: Nur Lesen (ICS)", "Status: Read-only (ICS)")
    }

    pub fn calendar_status_writable(&self) -> &'static str {
        self.phrase("Status: Schreibbar", "Status: Writable")
    }

    pub fn calendar_rsvp(&self) -> &'static str {
        self.phrase("RSVP", "RSVP")
    }

    pub fn calendar_rsvp_yes(&self) -> &'static str {
        self.phrase("Zusagen", "Accept")
    }

    pub fn calendar_rsvp_maybe(&self) -> &'static str {
        self.phrase("Vielleicht", "Maybe")
    }

    pub fn calendar_rsvp_no(&self) -> &'static str {
        self.phrase("Absagen", "Decline")
    }

    pub fn calendar_select_prompt(&self) -> &'static str {
        self.phrase(
            "Termin auswählen, um Details, Konflikte, RSVP & Smart-Join zu sehen.",
            "Select an event to see details, conflicts, RSVP & Smart-Join.",
        )
    }

    pub fn calendar_inspector(&self) -> &'static str {
        self.phrase("EINZELHEITEN", "INSPECTOR")
    }

    pub fn calendar_context_work(&self) -> &'static str {
        self.phrase("Arbeit", "Work")
    }

    pub fn calendar_context_personal(&self) -> &'static str {
        self.phrase("Privat", "Personal")
    }

    pub fn calendar_context_unknown(&self) -> &'static str {
        self.phrase("Unbekannt", "Unknown")
    }

    pub fn calendar_summarize(&self) -> &'static str {
        self.phrase("Zusammenfassen", "Summarize")
    }

    pub fn calendar_translate(&self) -> &'static str {
        self.phrase("Übersetzen", "Translate")
    }

    pub fn calendar_reminder_line(
        &self,
        title: &str,
        minutes: i64,
        platform: Option<&str>,
    ) -> String {
        let line = match self.interface_language {
            InterfaceLanguage::German => {
                format!("Erinnerung: «{title}» startet in {minutes} Min")
            }
            InterfaceLanguage::English => {
                format!("Reminder: \"{title}\" starts in {minutes} min")
            }
        };
        match platform {
            Some(platform) => format!("{line} ({platform})"),
            None => line,
        }
    }

    pub fn calendar_sync_notice(&self, source_message: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Sync-Hinweis (Cache bleibt erhalten): {source_message}")
            }
            InterfaceLanguage::English => {
                format!("Sync notice (cache is kept): {source_message}")
            }
        }
    }

    pub fn calendar_save_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Speichern fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Save failed: {error}"),
        }
    }

    /// Date the user sees. German is `09.10.2026`. English spells the month.
    pub(crate) fn visible_date(&self, date: NaiveDate) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("{:02}.{:02}.{}", date.day(), date.month(), date.year())
            }
            InterfaceLanguage::English => format!(
                "{} {} {}",
                date.day(),
                self.english_month_short(date.month()),
                date.year()
            ),
        }
    }

    pub(crate) fn visible_iso_date(&self, day: &str) -> String {
        NaiveDate::parse_from_str(day, "%Y-%m-%d")
            .map(|date| self.visible_date(date))
            .unwrap_or_else(|_| day.to_string())
    }

    pub(crate) fn visible_local_stamp(&self, dt: chrono::DateTime<chrono::Local>) -> String {
        format!(
            "{} {:02}:{:02}",
            self.visible_date(dt.date_naive()),
            dt.hour(),
            dt.minute()
        )
    }

    fn english_month_short(&self, month: u32) -> &'static str {
        const NAMES: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        NAMES[(month as usize).saturating_sub(1).min(NAMES.len() - 1)]
    }

    pub fn calendar_period_label(&self, date: NaiveDate) -> String {
        let month = self.calendar_month_name(date.month());
        format!("{month} {} ({})", date.year(), self.visible_date(date))
    }

    pub(super) fn calendar_month_name(&self, month: u32) -> &'static str {
        let names = match self.interface_language {
            InterfaceLanguage::German => [
                "Januar",
                "Februar",
                "März",
                "April",
                "Mai",
                "Juni",
                "Juli",
                "August",
                "September",
                "Oktober",
                "November",
                "Dezember",
            ],
            InterfaceLanguage::English => [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ],
        };
        names[(month as usize).saturating_sub(1).min(names.len() - 1)]
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn calendar_day_heading(&self, date: NaiveDate) -> String {
        let weekday = self.calendar_weekday_short(date.weekday());
        format!("{weekday} {}", self.visible_date(date))
    }

    pub fn calendar_weekday_short(&self, weekday: Weekday) -> &'static str {
        let names = match self.interface_language {
            InterfaceLanguage::German => ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
            InterfaceLanguage::English => ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        };
        names[weekday.num_days_from_monday() as usize]
    }

    pub fn calendar_all_day_chip(&self, title: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ganztägig: {title}"),
            InterfaceLanguage::English => format!("All day: {title}"),
        }
    }

    pub fn calendar_all_day_dated(&self, day: &str) -> String {
        let shown = self.visible_iso_date(day);
        match self.interface_language {
            InterfaceLanguage::German => format!("Ganztägig ({shown})"),
            InterfaceLanguage::English => format!("All day ({shown})"),
        }
    }

    pub fn calendar_sources_line(&self, sources: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Quellen: {sources}"),
            InterfaceLanguage::English => format!("Sources: {sources}"),
        }
    }

    pub fn calendar_join_label(&self, platform: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Beitreten ({platform})"),
            InterfaceLanguage::English => format!("Join ({platform})"),
        }
    }

    pub fn calendar_conflict_line(&self, names: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Termin-Konflikt mit: {names}"),
            InterfaceLanguage::English => format!("Event conflict with: {names}"),
        }
    }

    pub fn calendar_ical_line(&self, uid: &str) -> String {
        format!("iCal UID: {uid}")
    }

    pub fn calendar_location_line(&self, location: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ort: {location}"),
            InterfaceLanguage::English => format!("Location: {location}"),
        }
    }

    pub fn calendar_agenda_meta(&self, time_summary: &str, source_count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("{time_summary} | Quellen: {source_count}"),
            InterfaceLanguage::English => format!("{time_summary} | Sources: {source_count}"),
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn calendar_all_day_word(&self) -> &'static str {
        self.phrase("Ganztägig", "All day")
    }

    pub fn calendar_plain_badge(&self) -> &'static str {
        self.phrase("Kalender", "Calendar")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn hub_in(language: &str) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language(language);
        hub
    }

    #[test]
    fn german_calendar_heading_is_unified_kalender() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_heading(), "Unified Kalender");
    }

    #[test]
    fn english_event_location_placeholder_is_location_or_room() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_location_placeholder(),
            "Location / room (optional)"
        );
    }

    #[test]
    fn english_event_title_placeholder_is_event_title() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_title_placeholder(), "Event title");
    }

    #[test]
    fn english_calendar_heading_is_unified_calendar() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_heading(), "Unified Calendar");
    }

    #[test]
    fn german_today_says_the_day_is_free() {
        let hub = hub_in("de");
        assert_eq!(hub.today_day_is_free(), "Der Tag ist frei");
    }

    #[test]
    fn english_today_says_the_day_is_free() {
        let hub = hub_in("en");
        assert_eq!(hub.today_day_is_free(), "The day is free");
    }

    #[test]
    fn changing_language_updates_the_calendar_heading_immediately() {
        let mut hub = hub_in("de");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.calendar_heading(), "Unified Calendar");
    }

    #[test]
    fn changing_language_updates_today_immediately() {
        let mut hub = hub_in("de");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.today_day_is_free(), "The day is free");
    }

    #[test]
    fn german_today_heading_is_heute() {
        let hub = hub_in("de");
        assert_eq!(hub.today_heading(), "Heute");
    }

    #[test]
    fn english_today_heading_is_today() {
        let hub = hub_in("en");
        assert_eq!(hub.today_heading(), "Today");
    }

    #[test]
    fn german_today_has_nothing_to_join() {
        let hub = hub_in("de");
        assert_eq!(hub.today_nothing_to_join(), "Nichts zum Beitreten");
    }

    #[test]
    fn english_today_has_nothing_to_join() {
        let hub = hub_in("en");
        assert_eq!(hub.today_nothing_to_join(), "Nothing to join");
    }

    #[test]
    fn german_today_has_nothing_unread() {
        let hub = hub_in("de");
        assert_eq!(hub.today_nothing_unread(), "Nichts ungelesen");
    }

    #[test]
    fn english_today_has_nothing_unread() {
        let hub = hub_in("en");
        assert_eq!(hub.today_nothing_unread(), "Nothing unread");
    }

    #[test]
    fn german_today_all_chats_keeps_the_chats_name() {
        let hub = hub_in("de");
        assert_eq!(hub.today_all_chats(), "Alle Chats");
    }

    #[test]
    fn english_today_all_chats_keeps_the_chats_name() {
        let hub = hub_in("en");
        assert_eq!(hub.today_all_chats(), "All Chats");
    }

    #[test]
    fn german_today_returns_zur_agenda() {
        let hub = hub_in("de");
        assert_eq!(hub.today_back_to_agenda(), "Zur Agenda");
    }

    #[test]
    fn english_today_returns_back_to_the_agenda() {
        let hub = hub_in("en");
        assert_eq!(hub.today_back_to_agenda(), "Back to the agenda");
    }

    #[test]
    fn german_today_all_day_label_is_ganztaegig() {
        let hub = hub_in("de");
        assert_eq!(hub.today_all_day(), "ganztägig");
    }

    #[test]
    fn english_today_all_day_label_is_all_day() {
        let hub = hub_in("en");
        assert_eq!(hub.today_all_day(), "all day");
    }

    #[test]
    fn today_now_badge_localizes_jetzt_and_now() {
        assert_eq!(hub_in("de").today_now_badge(), "Jetzt");
        assert_eq!(hub_in("en").today_now_badge(), "Now");
    }

    #[test]
    fn today_agenda_heading_and_count_localize_for_german_and_english() {
        let de = hub_in("de");
        let en = hub_in("en");
        assert_eq!(de.today_agenda_heading(), "Agenda");
        assert_eq!(en.today_agenda_heading(), "Agenda");
        assert_eq!(de.today_agenda_count_label(1), "1 Termin");
        assert_eq!(de.today_agenda_count_label(3), "3 Termine");
        assert_eq!(en.today_agenda_count_label(1), "1 event");
        assert_eq!(en.today_agenda_count_label(3), "3 events");
    }

    #[test]
    fn german_calendar_jump_today_is_heute() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_jump_today(), "Heute");
    }

    #[test]
    fn english_calendar_jump_today_is_today() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_jump_today(), "Today");
    }

    #[test]
    fn german_calendar_new_event_button() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_new_event(), "+ Neuer Termin");
    }

    #[test]
    fn english_calendar_new_event_button() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_new_event(), "+ New event");
    }

    #[test]
    fn german_calendar_sync_idle_is_jetzt_syncen() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_sync_idle(), "Jetzt syncen");
    }

    #[test]
    fn english_calendar_sync_idle_is_sync_now() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_sync_idle(), "Sync now");
    }

    #[test]
    fn german_calendar_sync_busy_stays_sync() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_sync_busy(), "Sync…");
    }

    #[test]
    fn english_calendar_sync_busy_is_syncing() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_sync_busy(), "Syncing…");
    }

    #[test]
    fn german_calendar_view_day_is_1_tag() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_view_day(), "1 Tag");
    }

    #[test]
    fn english_calendar_view_day_is_1_day() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_view_day(), "1 Day");
    }

    #[test]
    fn german_calendar_view_week_is_2_woche() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_view_week(), "2 Woche");
    }

    #[test]
    fn english_calendar_view_week_is_2_week() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_view_week(), "2 Week");
    }

    #[test]
    fn german_calendar_view_month_is_3_monat() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_view_month(), "3 Monat");
    }

    #[test]
    fn english_calendar_view_month_is_3_month() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_view_month(), "3 Month");
    }

    #[test]
    fn german_calendar_view_agenda_keeps_agenda() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_view_agenda(), "4 Agenda");
    }

    #[test]
    fn english_calendar_view_agenda_keeps_agenda() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_view_agenda(), "4 Agenda");
    }

    #[test]
    fn german_calendar_empty_title_mentions_the_cache() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_empty_title(),
            "Noch keine Termine im lokalen Cache"
        );
    }

    #[test]
    fn english_calendar_empty_title() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_empty_title(),
            "No events in the local cache yet"
        );
    }

    #[test]
    fn german_calendar_empty_hint_uses_einstellungen_and_keeps_product_names() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_empty_hint(),
            "Verbinde unter Accounts & Einstellungen deinen Apple iCloud-, Nextcloud-, CalDAV- oder ICS-Kalender."
        );
    }

    #[test]
    fn english_calendar_empty_hint_keeps_product_names() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_empty_hint(),
            "Connect your Apple iCloud, Nextcloud, CalDAV, or ICS calendar under Accounts & Settings."
        );
    }

    #[test]
    fn german_calendar_connect_is_kalender_verbinden() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_connect(), "Kalender verbinden");
    }

    #[test]
    fn english_calendar_connect_is_connect_a_calendar() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_connect(), "Connect a calendar");
    }

    #[test]
    fn german_calendar_editor_new_is_neuer_termin() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_editor_new(), "Neuer Termin");
    }

    #[test]
    fn english_calendar_editor_new_is_new_event() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_editor_new(), "New event");
    }

    #[test]
    fn german_calendar_editor_edit_is_termin_bearbeiten() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_editor_edit(), "Termin bearbeiten");
    }

    #[test]
    fn english_calendar_editor_edit_is_edit_event() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_editor_edit(), "Edit event");
    }

    #[test]
    fn german_calendar_cancel_is_abbrechen() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_cancel(), "Abbrechen");
    }

    #[test]
    fn english_calendar_cancel_is_cancel() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_cancel(), "Cancel");
    }

    #[test]
    fn german_calendar_repeat_label() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_repeat_label(), "Wiederholung:");
    }

    #[test]
    fn english_calendar_repeat_label() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_repeat_label(), "Repeat:");
    }

    #[test]
    fn german_calendar_repeat_none_is_keine() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_repeat_none(), "Keine");
    }

    #[test]
    fn english_calendar_repeat_none_is_none() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_repeat_none(), "None");
    }

    #[test]
    fn german_calendar_repeat_daily_is_taeglich() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_repeat_daily(), "Täglich");
    }

    #[test]
    fn english_calendar_repeat_daily_is_daily() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_repeat_daily(), "Daily");
    }

    #[test]
    fn german_calendar_repeat_weekly_is_woechentlich() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_repeat_weekly(), "Wöchentlich");
    }

    #[test]
    fn english_calendar_repeat_weekly_is_weekly() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_repeat_weekly(), "Weekly");
    }

    #[test]
    fn german_calendar_repeat_monthly_is_monatlich() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_repeat_monthly(), "Monatlich");
    }

    #[test]
    fn english_calendar_repeat_monthly_is_monthly() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_repeat_monthly(), "Monthly");
    }

    #[test]
    fn german_calendar_online_meeting_label() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_online_meeting(), "Online-Meeting:");
    }

    #[test]
    fn english_calendar_online_meeting_label() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_online_meeting(), "Online meeting:");
    }

    #[test]
    fn german_calendar_link_none() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_link_none(), "Kein Link");
    }

    #[test]
    fn english_calendar_link_none() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_link_none(), "No link");
    }

    #[test]
    fn german_calendar_link_keeps_jitsi() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_link_jitsi(), "Jitsi-Raum");
    }

    #[test]
    fn english_calendar_link_keeps_jitsi() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_link_jitsi(), "Jitsi room");
    }

    #[test]
    fn german_calendar_keeps_google_meet() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_link_google_meet(), "Google Meet");
    }

    #[test]
    fn english_calendar_keeps_google_meet() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_link_google_meet(), "Google Meet");
    }

    #[test]
    fn german_calendar_link_keeps_teams() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_link_teams(), "Teams-Meeting");
    }

    #[test]
    fn english_calendar_link_keeps_teams() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_link_teams(), "Teams meeting");
    }

    #[test]
    fn german_calendar_link_custom_url() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_link_custom(), "Eigene URL");
    }

    #[test]
    fn english_calendar_link_custom_url() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_link_custom(), "Custom URL");
    }

    #[test]
    fn german_calendar_extra_calendars() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_extra_calendars(), "Zusätzliche Zielkalender:");
    }

    #[test]
    fn english_calendar_extra_calendars() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_extra_calendars(), "Additional calendars:");
    }

    #[test]
    fn german_calendar_save_is_termin_speichern() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_save(), "Termin speichern");
    }

    #[test]
    fn english_calendar_save_is_save_event() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_save(), "Save event");
    }

    #[test]
    fn german_calendar_title_required() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_title_required(),
            "Bitte einen Termin-Titel eingeben."
        );
    }

    #[test]
    fn english_calendar_title_required() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_title_required(), "Enter an event title.");
    }

    #[test]
    fn german_calendar_date_invalid() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_date_invalid(),
            "Datum bitte im Format YYYY-MM-DD eingeben."
        );
    }

    #[test]
    fn english_calendar_date_invalid() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_date_invalid(), "Enter the date as YYYY-MM-DD.");
    }

    #[test]
    fn german_calendar_start_invalid() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_start_invalid(),
            "Startzeit bitte im Format HH:MM eingeben."
        );
    }

    #[test]
    fn english_calendar_start_invalid() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_start_invalid(),
            "Enter the start time as HH:MM."
        );
    }

    #[test]
    fn german_calendar_end_invalid() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_end_invalid(),
            "Endzeit bitte im Format HH:MM eingeben."
        );
    }

    #[test]
    fn english_calendar_end_invalid() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_end_invalid(), "Enter the end time as HH:MM.");
    }

    #[test]
    fn german_calendar_join_now() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_join_now(), "Jetzt beitreten");
    }

    #[test]
    fn english_calendar_join_now() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_join_now(), "Join now");
    }

    #[test]
    fn german_calendar_dismiss_is_ausblenden() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_dismiss(), "Ausblenden");
    }

    #[test]
    fn english_calendar_dismiss_is_dismiss() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_dismiss(), "Dismiss");
    }

    #[test]
    fn german_calendar_read_only_status_keeps_ics() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_status_read_only(), "Status: Nur Lesen (ICS)");
    }

    #[test]
    fn english_calendar_read_only_status_keeps_ics() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_status_read_only(), "Status: Read-only (ICS)");
    }

    #[test]
    fn german_calendar_writable_status() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_status_writable(), "Status: Schreibbar");
    }

    #[test]
    fn english_calendar_writable_status() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_status_writable(), "Status: Writable");
    }

    #[test]
    fn german_calendar_rsvp_stays_rsvp() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_rsvp(), "RSVP");
    }

    #[test]
    fn english_calendar_rsvp_stays_rsvp() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_rsvp(), "RSVP");
    }

    #[test]
    fn german_calendar_rsvp_yes_is_zusagen() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_rsvp_yes(), "Zusagen");
    }

    #[test]
    fn english_calendar_rsvp_yes_is_accept() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_rsvp_yes(), "Accept");
    }

    #[test]
    fn german_calendar_rsvp_maybe_is_vielleicht() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_rsvp_maybe(), "Vielleicht");
    }

    #[test]
    fn english_calendar_rsvp_maybe_is_maybe() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_rsvp_maybe(), "Maybe");
    }

    #[test]
    fn german_calendar_rsvp_no_is_absagen() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_rsvp_no(), "Absagen");
    }

    #[test]
    fn english_calendar_rsvp_no_is_decline() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_rsvp_no(), "Decline");
    }

    #[test]
    fn german_calendar_select_prompt_keeps_rsvp_and_smart_join() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_select_prompt(),
            "Termin auswählen, um Details, Konflikte, RSVP & Smart-Join zu sehen."
        );
    }

    #[test]
    fn english_calendar_select_prompt_keeps_rsvp_and_smart_join() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_select_prompt(),
            "Select an event to see details, conflicts, RSVP & Smart-Join."
        );
    }

    #[test]
    fn german_calendar_inspector_is_einzelheiten() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_inspector(), "EINZELHEITEN");
    }

    #[test]
    fn english_calendar_inspector_is_inspector() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_inspector(), "INSPECTOR");
    }

    #[test]
    fn german_calendar_context_work_is_arbeit() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_context_work(), "Arbeit");
    }

    #[test]
    fn english_calendar_context_work_is_work() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_context_work(), "Work");
    }

    #[test]
    fn german_calendar_context_personal_is_privat() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_context_personal(), "Privat");
    }

    #[test]
    fn english_calendar_context_personal_is_personal() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_context_personal(), "Personal");
    }

    #[test]
    fn german_calendar_context_unknown_is_unbekannt() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_context_unknown(), "Unbekannt");
    }

    #[test]
    fn english_calendar_context_unknown_is_unknown() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_context_unknown(), "Unknown");
    }

    #[test]
    fn german_calendar_summarize() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_summarize(), "Zusammenfassen");
    }

    #[test]
    fn english_calendar_summarize() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_summarize(), "Summarize");
    }

    #[test]
    fn german_calendar_translate() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_translate(), "Übersetzen");
    }

    #[test]
    fn english_calendar_translate() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_translate(), "Translate");
    }

    #[test]
    fn german_calendar_reminder_uses_swiss_quotes() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_reminder_line("Standup", 5, None),
            "Erinnerung: «Standup» startet in 5 Min"
        );
    }

    #[test]
    fn english_calendar_reminder_uses_straight_quotes() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_reminder_line("Standup", 5, None),
            "Reminder: \"Standup\" starts in 5 min"
        );
    }

    #[test]
    fn german_calendar_reminder_keeps_the_teams_product_name() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_reminder_line("Standup", 5, Some("Teams")),
            "Erinnerung: «Standup» startet in 5 Min (Teams)"
        );
    }

    #[test]
    fn german_sync_notice_leaves_the_source_diagnostic_untranslated() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_sync_notice("CalDAV 401 Unauthorized"),
            "Sync-Hinweis (Cache bleibt erhalten): CalDAV 401 Unauthorized"
        );
    }

    #[test]
    fn english_sync_notice_leaves_the_source_diagnostic_untranslated() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_sync_notice("CalDAV 401 Unauthorized"),
            "Sync notice (cache is kept): CalDAV 401 Unauthorized"
        );
    }

    #[test]
    fn german_save_failed_leaves_the_provider_error_untranslated() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_save_failed("CalDAV 409 Conflict"),
            "Speichern fehlgeschlagen: CalDAV 409 Conflict"
        );
    }

    #[test]
    fn english_save_failed_leaves_the_provider_error_untranslated() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_save_failed("CalDAV 409 Conflict"),
            "Save failed: CalDAV 409 Conflict"
        );
    }

    #[test]
    fn german_calendar_period_label_uses_oktober_and_a_swiss_day() {
        let hub = hub_in("de");
        let day = NaiveDate::from_ymd_opt(2026, 10, 9).expect("day");
        assert_eq!(hub.calendar_period_label(day), "Oktober 2026 (09.10.2026)");
    }

    #[test]
    fn german_calendar_period_label_spells_maerz_with_an_umlaut() {
        let hub = hub_in("de");
        let day = NaiveDate::from_ymd_opt(2026, 3, 1).expect("day");
        assert_eq!(hub.calendar_period_label(day), "März 2026 (01.03.2026)");
    }

    #[test]
    fn english_calendar_period_label_uses_october() {
        let hub = hub_in("en");
        let day = NaiveDate::from_ymd_opt(2026, 10, 9).expect("day");
        assert_eq!(hub.calendar_period_label(day), "October 2026 (9 Oct 2026)");
    }

    #[test]
    fn german_calendar_monday_heading_is_mo() {
        let hub = hub_in("de");
        let day = NaiveDate::from_ymd_opt(2026, 10, 5).expect("monday");
        assert_eq!(hub.calendar_day_heading(day), "Mo 05.10.2026");
    }

    #[test]
    fn english_calendar_monday_heading_is_mon() {
        let hub = hub_in("en");
        let day = NaiveDate::from_ymd_opt(2026, 10, 5).expect("monday");
        assert_eq!(hub.calendar_day_heading(day), "Mon 5 Oct 2026");
    }

    #[test]
    fn german_calendar_all_day_chip_prefixes_ganztaegig() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_all_day_chip("Feiertag"), "Ganztägig: Feiertag");
    }

    #[test]
    fn english_calendar_all_day_chip_prefixes_all_day() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_all_day_chip("Feiertag"), "All day: Feiertag");
    }

    #[test]
    fn german_calendar_all_day_date_keeps_the_iso_day() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_all_day_dated("2026-10-09"),
            "Ganztägig (09.10.2026)"
        );
    }

    #[test]
    fn english_calendar_all_day_date_keeps_the_iso_day() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_all_day_dated("2026-10-09"),
            "All day (9 Oct 2026)"
        );
    }

    #[test]
    fn german_calendar_sources_line() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_sources_line("Arbeit (Arbeit)"),
            "Quellen: Arbeit (Arbeit)"
        );
    }

    #[test]
    fn english_calendar_sources_line() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_sources_line("Work (Work)"),
            "Sources: Work (Work)"
        );
    }

    #[test]
    fn german_calendar_join_label_keeps_teams() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_join_label("Teams"), "Beitreten (Teams)");
    }

    #[test]
    fn english_calendar_join_label_keeps_teams() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_join_label("Teams"), "Join (Teams)");
    }

    #[test]
    fn german_calendar_conflict_line() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_conflict_line("Planung"),
            "Termin-Konflikt mit: Planung"
        );
    }

    #[test]
    fn english_calendar_conflict_line() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_conflict_line("Planung"),
            "Event conflict with: Planung"
        );
    }

    #[test]
    fn german_calendar_ical_uid_keeps_the_product_name() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_ical_line("abc"), "iCal UID: abc");
    }

    #[test]
    fn english_calendar_ical_uid_keeps_the_product_name() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_ical_line("abc"), "iCal UID: abc");
    }

    #[test]
    fn german_calendar_location_line() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_location_line("Bern"), "Ort: Bern");
    }

    #[test]
    fn english_calendar_location_line() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_location_line("Bern"), "Location: Bern");
    }

    #[test]
    fn german_calendar_agenda_meta_says_quellen() {
        let hub = hub_in("de");
        assert_eq!(
            hub.calendar_agenda_meta("09:00–10:00", 2),
            "09:00–10:00 | Quellen: 2"
        );
    }

    #[test]
    fn english_calendar_agenda_meta_says_sources() {
        let hub = hub_in("en");
        assert_eq!(
            hub.calendar_agenda_meta("09:00–10:00", 2),
            "09:00–10:00 | Sources: 2"
        );
    }

    #[test]
    fn english_today_agenda_labels_an_all_day_event_all_day() {
        let mut hub = hub_in("en");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        hub.cached_events.push(UnifiedEvent {
            id: "feiertag".into(),
            title: "Feiertag".into(),
            all_day_date: Some("2026-06-15".into()),
            ..UnifiedEvent::default()
        });
        let row = hub.today_agenda(now).into_iter().next().expect("row");
        assert_eq!(row.time_label, "all day 15 Jun 2026");
    }

    #[test]
    fn english_today_join_with_nothing_reports_the_catalog_line() {
        let mut hub = hub_in("en");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        let err = hub.join_today_slot(now).expect_err("nothing to join");
        assert_eq!(err.to_string(), "Nothing to join");
    }

    #[test]
    fn german_calendar_all_day_word_is_ganztaegig() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_all_day_word(), "Ganztägig");
    }

    #[test]
    fn english_calendar_all_day_word_is_all_day() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_all_day_word(), "All day");
    }

    #[test]
    fn german_calendar_plain_badge_is_kalender() {
        let hub = hub_in("de");
        assert_eq!(hub.calendar_plain_badge(), "Kalender");
    }

    #[test]
    fn english_calendar_plain_badge_is_calendar() {
        let hub = hub_in("en");
        assert_eq!(hub.calendar_plain_badge(), "Calendar");
    }

    #[test]
    fn today_unread_heading_localizes_german_and_english() {
        assert_eq!(hub_in("de").today_unread_heading(), "Ungelesen");
        assert_eq!(hub_in("en").today_unread_heading(), "Unread");
    }
}
