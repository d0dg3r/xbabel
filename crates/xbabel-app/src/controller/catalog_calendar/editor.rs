//! The calendar's right column and its event editor: which mode the column is in
//! (inspector or editor), the date picked in the mini month, and the target
//! **CalendarSource** of a new **UnifiedEvent**, in the active **InterfaceLanguage**. The
//! shell renders it in `ui_calendar/editor.rs`.

use super::*;
use chrono::{NaiveDateTime, NaiveTime, TimeZone};

/// Which mode the calendar's right column is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarRightColumn {
    Inspector,
    Editor,
}

/// The open event editor: what it edits and what it returns to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarEditor {
    /// The **UnifiedEvent** being edited; `None` for a new one.
    editing_event_id: Option<String>,
    /// The day picked in the mini month.
    date: NaiveDate,
    /// The first day of the month the mini month shows.
    shown_month: NaiveDate,
    /// The **CalendarSource** a new **UnifiedEvent** is saved into.
    target_source_id: Option<String>,
}

/// One writable **CalendarSource** a new **UnifiedEvent** can be saved into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorTargetSource {
    pub id: String,
    pub name: String,
    pub color_hex: String,
    pub chosen: bool,
}

/// One day cell of the editor's mini month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditorMiniDay {
    pub date: NaiveDate,
    /// `false` for the leading and trailing days of the neighbour months.
    pub in_month: bool,
    pub picked: bool,
}

/// The editor's mini month: «Juni 2026» over six Monday-first weeks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorMiniMonth {
    pub title: String,
    pub days: Vec<EditorMiniDay>,
}

/// What the editor's form fields hold besides the date and the target calendar. The start
/// and end times are local times on the day picked in the mini month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorForm {
    pub title: String,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub location: Option<String>,
    pub description: Option<String>,
    pub repeat: SimpleRepeat,
    pub meeting_link: MeetingLinkChoice,
    pub extra_target_source_ids: Vec<String>,
}

/// The instant of a local time on a local day.
fn local_epoch(date: NaiveDate, time: NaiveTime) -> i64 {
    let local = NaiveDateTime::new(date, time);
    Local
        .from_local_datetime(&local)
        .earliest()
        .map(|dt| dt.timestamp())
        .unwrap_or_else(|| local.and_utc().timestamp())
}

/// The local calendar day of an instant; the editor's start and end times are local too.
fn local_day(epoch_secs: i64) -> Option<NaiveDate> {
    DateTime::from_timestamp(epoch_secs, 0).map(|dt| dt.with_timezone(&Local).date_naive())
}

fn first_of_month(date: NaiveDate) -> NaiveDate {
    date.with_day(1).unwrap_or(date)
}

impl HubController {
    /// The mode of the calendar's right column: the editor while one is open.
    pub fn calendar_right_column(&self) -> CalendarRightColumn {
        if self.calendar_editor.is_some() {
            CalendarRightColumn::Editor
        } else {
            CalendarRightColumn::Inspector
        }
    }

    /// Whether the shell docks the right column: on **Calendar**, while the editor is open
    /// or a **UnifiedEvent** is selected.
    pub fn calendar_right_column_shown(&self) -> bool {
        self.calendar_inspector_visible()
            && (self.calendar_editor.is_some() || self.selected_event().is_some())
    }

    /// The paint role of «+ New event» in the calendar header. On **Calendar** it is the
    /// filled primary in inspector and editor mode alike, so the header keeps its style;
    /// only the empty-connect state hands the primary to «Connect».
    pub fn calendar_new_event_role(&self) -> crate::surface::CalendarAction {
        let on_calendar = self.section() == HubSection::Calendar;
        let empty_connect = on_calendar
            && self.events_for_active_view().is_empty()
            && self.config().calendar_sources.is_empty();
        if on_calendar && !empty_connect {
            crate::surface::CalendarAction::CommitOrEnter
        } else {
            crate::surface::CalendarAction::Secondary
        }
    }

    /// «+ New event»: the right column switches to the editor for a new **UnifiedEvent**.
    pub fn begin_new_event(&mut self) {
        self.open_calendar_editor(None, self.anchor_date());
    }

    /// An accepted calendar **DraftProposal** or a picked slot: the editor opens prefilled,
    /// on the day the prefill starts.
    pub fn begin_prefilled_event(&mut self, prefill: &EventEditorPrefill) {
        let date = local_day(prefill.start_epoch_secs).unwrap_or(self.anchor_date());
        self.open_calendar_editor(prefill.event_id.clone(), date);
    }

    /// «Edit event»: the right column switches to the editor for the selected, writable
    /// **UnifiedEvent**. Returns `false` and stays on the inspector otherwise.
    pub fn begin_edit_selected_event(&mut self) -> bool {
        let Some(event) = self.selected_event().filter(|ev| !ev.read_only) else {
            return false;
        };
        let editing = Some(event.id.clone());
        let date = local_day(event.start_epoch_secs).unwrap_or(self.anchor_date());
        self.open_calendar_editor(editing, date);
        true
    }

    /// A new **UnifiedEvent** preselects the default **CalendarSource** of the active
    /// **Context**; an edited one keeps its calendars.
    fn open_calendar_editor(&mut self, editing_event_id: Option<String>, date: NaiveDate) {
        let target_source_id = if editing_event_id.is_none() {
            self.resolve_write_targets(None, &[])
                .into_iter()
                .next()
                .map(|source| source.id)
        } else {
            None
        };
        self.calendar_editor = Some(CalendarEditor {
            editing_event_id,
            date,
            shown_month: first_of_month(date),
            target_source_id,
        });
    }

    /// The mini month of the open editor, `None` while the inspector shows.
    pub fn editor_mini_month(&self) -> Option<EditorMiniMonth> {
        let editor = self.calendar_editor.as_ref()?;
        let first = editor.shown_month;
        let grid_start = first.week(Weekday::Mon).first_day();
        let days = (0..42)
            .map(|offset| {
                let date = grid_start + Duration::days(offset);
                EditorMiniDay {
                    date,
                    in_month: date.month() == first.month(),
                    picked: date == editor.date,
                }
            })
            .collect();
        Some(EditorMiniMonth {
            title: format!(
                "{} {}",
                self.calendar_month_name(first.month()),
                first.year()
            ),
            days,
        })
    }

    /// Month and year above the week rail's mini month («Dezember 2026» / «December 2026»).
    pub fn calendar_rail_month_title(&self) -> String {
        let anchor = self.anchor_date;
        format!(
            "{} {}",
            self.calendar_month_name(anchor.month()),
            anchor.year()
        )
    }

    /// The day picked in the mini month, `None` while the inspector shows.
    pub fn editor_date(&self) -> Option<NaiveDate> {
        self.calendar_editor.as_ref().map(|ed| ed.date)
    }

    /// A click on a mini month day: that day becomes the editor's date.
    pub fn pick_editor_date(&mut self, date: NaiveDate) {
        if let Some(editor) = self.calendar_editor.as_mut() {
            editor.date = date;
            editor.shown_month = first_of_month(date);
        }
    }

    /// The mini month's previous / next arrow: shows another month, the picked day stays.
    pub fn step_editor_month(&mut self, delta: i32) {
        if let Some(editor) = self.calendar_editor.as_mut() {
            let months = Months::new(delta.unsigned_abs());
            let shown = if delta >= 0 {
                editor.shown_month.checked_add_months(months)
            } else {
                editor.shown_month.checked_sub_months(months)
            };
            editor.shown_month = shown.unwrap_or(editor.shown_month);
        }
    }

    /// Save: writes the **UnifiedEvent** on the day picked in the mini month, then the right
    /// column shows the inspector of the saved **UnifiedEvent**. On an error the editor stays.
    pub fn save_event_editor(&mut self, form: EditorForm) -> Result<UnifiedEvent, StoreError> {
        let (editing, date, target) = match &self.calendar_editor {
            Some(editor) => (
                editor.editing_event_id.clone(),
                editor.date,
                editor.target_source_id.clone(),
            ),
            None => (None, self.anchor_date(), None),
        };
        let start_epoch_secs = local_epoch(date, form.start);
        let end_epoch_secs = local_epoch(date, form.end).max(start_epoch_secs + 300);
        let draft = EventDraft {
            title: form.title,
            start_epoch_secs,
            end_epoch_secs,
            location: form.location,
            description: form.description,
            repeat: form.repeat,
            meeting_link: form.meeting_link,
            extra_target_source_ids: form.extra_target_source_ids,
        };
        let saved = match editing {
            Some(id) => self.update_event(&id, draft)?,
            None => self.create_event_into(draft, target.as_deref())?,
        };
        self.calendar_editor = None;
        self.select_event(&saved.id);
        Ok(saved)
    }

    /// The target choice of a new **UnifiedEvent**: every enabled, writable **CalendarSource**
    /// of the active **Context**, the chosen one marked. Empty while editing or closed.
    pub fn editor_target_sources(&self) -> Vec<EditorTargetSource> {
        let Some(editor) = self
            .calendar_editor
            .as_ref()
            .filter(|ed| ed.editing_event_id.is_none())
        else {
            return Vec::new();
        };
        self.writable_sources_for_active_context()
            .into_iter()
            .map(|source| EditorTargetSource {
                id: source.id.clone(),
                name: source.name.clone(),
                color_hex: source.color_hex.clone(),
                chosen: editor.target_source_id.as_deref() == Some(source.id.as_str()),
            })
            .collect()
    }

    /// A click on a calendar of the target choice: the new **UnifiedEvent** goes there.
    pub fn choose_editor_target_source(&mut self, source_id: &str) {
        let offered = self
            .writable_sources_for_active_context()
            .iter()
            .any(|source| source.id == source_id);
        if let Some(editor) = self.calendar_editor.as_mut().filter(|_| offered) {
            editor.target_source_id = Some(source_id.to_string());
        }
    }

    /// «Neuer Termin» / «Termin bearbeiten» over the open editor.
    pub fn calendar_editor_heading(&self) -> &'static str {
        match self.calendar_editor.as_ref().map(|ed| &ed.editing_event_id) {
            Some(Some(_)) => self.calendar_editor_edit(),
            _ => self.calendar_editor_new(),
        }
    }

    /// Cancel: the right column shows the inspector of the selected **UnifiedEvent** again.
    pub fn cancel_event_editor(&mut self) {
        self.calendar_editor = None;
    }

    pub fn calendar_editor_new(&self) -> &'static str {
        self.phrase("Neuer Termin", "New event")
    }

    pub fn calendar_editor_edit(&self) -> &'static str {
        self.phrase("Termin bearbeiten", "Edit event")
    }

    /// Heading over the target **CalendarSource** choice of a new **UnifiedEvent**.
    pub fn calendar_editor_target_heading(&self) -> &'static str {
        self.phrase("Kalender", "Calendar")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn source(id: &str, context: ContextKind, name: &str) -> CalendarSourceConfig {
        CalendarSourceConfig {
            id: id.into(),
            account_id: AccountId(format!("acc-{id}")),
            kind: CalendarSourceKind::IcsFeed,
            context,
            name: name.into(),
            color_hex: "#2DD4BF".into(),
            enabled: true,
            writable: true,
            url: String::new(),
            username: None,
        }
    }

    fn hub_with(config: HubConfig) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        HubController::boot(config, Box::new(store)).expect("boot")
    }

    fn hub() -> HubController {
        hub_with(HubConfig::default())
    }

    /// A Hub with one writable work calendar and «Standup» selected.
    fn hub_with_standup_selected() -> HubController {
        let mut hub = hub_with(HubConfig {
            calendar_sources: vec![source("src-work", ContextKind::Work, "Arbeit")],
            ..HubConfig::default()
        });
        hub.cached_events.push(UnifiedEvent {
            id: "ev-standup".into(),
            title: "Standup".into(),
            start_epoch_secs: 1_781_490_600,
            end_epoch_secs: 1_781_492_400,
            source_ids: vec!["src-work".into()],
            ..UnifiedEvent::default()
        });
        hub.select_event("ev-standup");
        hub
    }

    fn hub_in(language: &str) -> HubController {
        let mut hub = hub();
        hub.resolve_interface_language(language);
        hub
    }

    #[test]
    fn new_event_stays_the_filled_primary_in_inspector_and_editor_mode() {
        let mut hub = hub_with_standup_selected();
        hub.set_section(HubSection::Calendar);
        assert_eq!(
            hub.calendar_new_event_role(),
            crate::surface::CalendarAction::CommitOrEnter
        );
        hub.begin_new_event();
        assert_eq!(hub.calendar_right_column(), CalendarRightColumn::Editor);
        assert_eq!(
            hub.calendar_new_event_role(),
            crate::surface::CalendarAction::CommitOrEnter
        );
    }

    #[test]
    fn german_calendar_rail_month_title_names_the_anchor_month_in_german() {
        let mut hub = hub_in("de");
        hub.set_anchor_date(day(2026, 12, 10));
        assert_eq!(hub.calendar_rail_month_title(), "Dezember 2026");
    }

    #[test]
    fn english_calendar_rail_month_title_names_the_anchor_month_in_english() {
        let mut hub = hub_in("en");
        hub.set_anchor_date(day(2026, 12, 10));
        assert_eq!(hub.calendar_rail_month_title(), "December 2026");
    }

    #[test]
    fn german_calendar_editor_new_is_neuer_termin() {
        assert_eq!(hub_in("de").calendar_editor_new(), "Neuer Termin");
    }

    #[test]
    fn english_calendar_editor_new_is_new_event() {
        assert_eq!(hub_in("en").calendar_editor_new(), "New event");
    }

    #[test]
    fn german_calendar_editor_edit_is_termin_bearbeiten() {
        assert_eq!(hub_in("de").calendar_editor_edit(), "Termin bearbeiten");
    }

    #[test]
    fn english_calendar_editor_edit_is_edit_event() {
        assert_eq!(hub_in("en").calendar_editor_edit(), "Edit event");
    }

    #[test]
    fn right_column_is_the_inspector_until_new_event_opens_the_editor() {
        let mut hub = hub();
        assert_eq!(hub.calendar_right_column(), CalendarRightColumn::Inspector);
        hub.begin_new_event();
        assert_eq!(hub.calendar_right_column(), CalendarRightColumn::Editor);
    }

    #[test]
    fn cancel_returns_the_right_column_to_the_inspector_of_the_selected_event() {
        let mut hub = hub_with_standup_selected();
        hub.begin_new_event();
        hub.cancel_event_editor();
        assert_eq!(hub.calendar_right_column(), CalendarRightColumn::Inspector);
        assert_eq!(
            hub.selected_event().map(|ev| ev.title.as_str()),
            Some("Standup")
        );
    }

    #[test]
    fn edit_event_opens_the_editor_headed_edit_event() {
        let mut hub = hub_with_standup_selected();
        hub.resolve_interface_language("en");
        hub.begin_edit_selected_event();
        assert_eq!(hub.calendar_right_column(), CalendarRightColumn::Editor);
        assert_eq!(hub.calendar_editor_heading(), "Edit event");
    }

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("date")
    }

    #[test]
    fn new_event_mini_month_shows_the_anchor_month_with_the_anchor_day_picked() {
        let mut hub = hub_in("en");
        hub.set_anchor_date(day(2026, 6, 15));
        hub.begin_new_event();
        let month = hub.editor_mini_month().expect("editor open");
        assert_eq!(month.title, "June 2026");
        assert_eq!(month.days.first().map(|d| d.date), Some(day(2026, 6, 1)));
        let picked: Vec<_> = month
            .days
            .iter()
            .filter(|d| d.picked)
            .map(|d| d.date)
            .collect();
        assert_eq!(picked, vec![day(2026, 6, 15)]);
    }

    #[test]
    fn picking_a_day_in_the_mini_month_sets_the_editor_date() {
        let mut hub = hub();
        hub.set_anchor_date(day(2026, 6, 15));
        hub.begin_new_event();
        hub.pick_editor_date(day(2026, 6, 20));
        assert_eq!(hub.editor_date(), Some(day(2026, 6, 20)));
    }

    #[test]
    fn stepping_the_mini_month_shows_the_next_month_and_keeps_the_picked_day() {
        let mut hub = hub_in("de");
        hub.set_anchor_date(day(2026, 6, 15));
        hub.begin_new_event();
        hub.step_editor_month(1);
        assert_eq!(
            hub.editor_mini_month().map(|m| m.title),
            Some("Juli 2026".to_string())
        );
        assert_eq!(hub.editor_date(), Some(day(2026, 6, 15)));
    }

    #[test]
    fn edit_event_picks_the_day_of_the_event_not_the_anchor_day() {
        let mut hub = hub_with_standup_selected();
        hub.set_anchor_date(day(2026, 6, 1));
        hub.begin_edit_selected_event();
        assert_eq!(hub.editor_date(), Some(day(2026, 6, 15)));
    }

    fn review_form() -> EditorForm {
        EditorForm {
            title: "Review".into(),
            start: NaiveTime::from_hms_opt(10, 0, 0).expect("time"),
            end: NaiveTime::from_hms_opt(11, 0, 0).expect("time"),
            location: None,
            description: None,
            repeat: SimpleRepeat::None,
            meeting_link: MeetingLinkChoice::None,
            extra_target_source_ids: Vec::new(),
        }
    }

    #[test]
    fn save_returns_the_right_column_to_the_inspector_of_the_saved_event() {
        let mut hub = hub_with_standup_selected();
        hub.set_anchor_date(day(2026, 6, 15));
        hub.begin_new_event();
        hub.save_event_editor(review_form()).expect("saved");
        assert_eq!(hub.calendar_right_column(), CalendarRightColumn::Inspector);
        assert_eq!(
            hub.selected_event().map(|ev| ev.title.as_str()),
            Some("Review")
        );
    }

    #[test]
    fn saved_event_starts_on_the_day_picked_in_the_mini_month() {
        let mut hub = hub_with_standup_selected();
        hub.set_anchor_date(day(2026, 6, 15));
        hub.begin_new_event();
        hub.pick_editor_date(day(2026, 6, 20));
        let saved = hub.save_event_editor(review_form()).expect("saved");
        let start = DateTime::from_timestamp(saved.start_epoch_secs, 0)
            .expect("instant")
            .with_timezone(&Local)
            .naive_local();
        assert_eq!(start, day(2026, 6, 20).and_hms_opt(10, 0, 0).expect("time"));
    }

    /// Two writable work calendars, «Team» the work default, in the work **Context**.
    fn hub_with_work_default_team() -> HubController {
        let mut hub = hub_with(HubConfig {
            calendar_sources: vec![
                source("src-arbeit", ContextKind::Work, "Arbeit"),
                source("src-team", ContextKind::Work, "Team"),
            ],
            work_default_calendar_id: Some("src-team".into()),
            ..HubConfig::default()
        });
        hub.set_context_filter(ContextFilter::Work);
        hub
    }

    #[test]
    fn new_event_preselects_the_default_calendar_of_the_active_context() {
        let mut hub = hub_with_work_default_team();
        hub.begin_new_event();
        let chosen: Vec<_> = hub
            .editor_target_sources()
            .into_iter()
            .filter(|source| source.chosen)
            .map(|source| source.name)
            .collect();
        assert_eq!(chosen, vec!["Team".to_string()]);
    }

    #[test]
    fn target_choice_lists_only_enabled_writable_calendars() {
        let mut hub = hub_with(HubConfig {
            calendar_sources: vec![
                source("src-arbeit", ContextKind::Work, "Arbeit"),
                CalendarSourceConfig {
                    enabled: false,
                    ..source("src-off", ContextKind::Work, "Aus")
                },
                CalendarSourceConfig {
                    writable: false,
                    ..source("src-feed", ContextKind::Work, "Feiertage")
                },
            ],
            ..HubConfig::default()
        });
        hub.begin_new_event();
        let names: Vec<_> = hub
            .editor_target_sources()
            .into_iter()
            .map(|source| source.name)
            .collect();
        assert_eq!(names, vec!["Arbeit".to_string()]);
    }

    #[test]
    fn new_event_is_saved_into_the_calendar_the_user_chose() {
        let mut hub = hub_with_work_default_team();
        hub.begin_new_event();
        hub.choose_editor_target_source("src-arbeit");
        let saved = hub.save_event_editor(review_form()).expect("saved");
        assert_eq!(saved.source_ids, vec!["src-arbeit".to_string()]);
    }

    #[test]
    fn prefilled_event_opens_the_editor_on_the_day_of_its_start() {
        let mut hub = hub();
        hub.set_anchor_date(day(2026, 6, 1));
        hub.begin_prefilled_event(&EventEditorPrefill {
            event_id: None,
            title: "Sync".into(),
            start_epoch_secs: 1_781_490_600,
            end_epoch_secs: 1_781_492_400,
            description: None,
            location: None,
            attendee_email: None,
        });
        assert_eq!(hub.calendar_right_column(), CalendarRightColumn::Editor);
        assert_eq!(hub.editor_date(), Some(day(2026, 6, 15)));
    }

    #[test]
    fn target_choice_is_headed_calendar_in_the_active_language() {
        assert_eq!(hub_in("de").calendar_editor_target_heading(), "Kalender");
        assert_eq!(hub_in("en").calendar_editor_target_heading(), "Calendar");
    }

    #[test]
    fn calendar_shows_the_right_column_for_the_editor_with_nothing_selected() {
        let mut hub = hub();
        hub.set_section(HubSection::Calendar);
        assert!(!hub.calendar_right_column_shown());
        hub.begin_new_event();
        assert!(hub.calendar_right_column_shown());
    }
}
