use std::collections::HashMap;
use xbabel_core::{AccountId, ContextFilter, ContextKind, UnifiedEvent};
use xbabel_store::{HubConfig, HubStore, StoreError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubSection {
    Calendar,
    Chats,
    Calls,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarView {
    Day,
    Week,
    Month,
    Agenda,
}

pub struct HubController {
    config: HubConfig,
    store: Box<dyn HubStore>,
    section: HubSection,
    context_filter: ContextFilter,
    calendar_view: CalendarView,
    cached_events: Vec<UnifiedEvent>,
    selected_event_id: Option<String>,
}

impl HubController {
    pub fn boot(config: HubConfig, store: Box<dyn HubStore>) -> Result<Self, StoreError> {
        let cached_events = store.list_events_in_range(i64::MIN / 2, i64::MAX / 2)?;
        Ok(Self {
            config,
            store,
            section: HubSection::Calendar,
            context_filter: ContextFilter::All,
            calendar_view: CalendarView::Week,
            cached_events,
            selected_event_id: None,
        })
    }

    pub fn config(&self) -> &HubConfig {
        &self.config
    }

    pub fn section(&self) -> HubSection {
        self.section
    }

    pub fn set_section(&mut self, section: HubSection) {
        self.section = section;
    }

    pub fn context_filter(&self) -> ContextFilter {
        self.context_filter
    }

    pub fn set_context_filter(&mut self, filter: ContextFilter) {
        self.context_filter = filter;
        let still_visible = self
            .selected_event_id
            .as_deref()
            .is_some_and(|id| self.visible_events().iter().any(|ev| ev.id == id));
        if !still_visible {
            self.selected_event_id = None;
        }
    }

    pub fn calendar_view(&self) -> CalendarView {
        self.calendar_view
    }

    pub fn set_calendar_view(&mut self, view: CalendarView) {
        self.calendar_view = view;
    }

    pub fn visible_events(&self) -> Vec<&UnifiedEvent> {
        let account_contexts: HashMap<&AccountId, ContextKind> = self
            .config
            .accounts
            .iter()
            .map(|acc| (&acc.id, acc.context))
            .collect();

        self.cached_events
            .iter()
            .filter(|ev| {
                if self.context_filter == ContextFilter::All {
                    return true;
                }
                if ev.source_accounts.is_empty() {
                    return true;
                }
                ev.source_accounts.iter().any(|acc_id| {
                    account_contexts
                        .get(acc_id)
                        .copied()
                        .is_some_and(|ctx| self.context_filter.matches(ctx))
                })
            })
            .collect()
    }

    pub fn select_event(&mut self, event_id: &str) {
        if self.visible_events().iter().any(|ev| ev.id == event_id) {
            self.selected_event_id = Some(event_id.to_string());
        } else {
            self.selected_event_id = None;
        }
    }

    pub fn selected_event(&self) -> Option<&UnifiedEvent> {
        let id = self.selected_event_id.as_deref()?;
        self.visible_events().into_iter().find(|ev| ev.id == id)
    }

    #[allow(dead_code)]
    pub fn store(&self) -> &dyn HubStore {
        &*self.store
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{AccountId, CalendarSourceKind, ContextFilter, ContextKind, ProviderKind, UnifiedEvent};
    use xbabel_store::{AccountConfig, CalendarSourceConfig, HubConfig, HubStore, SqliteHubStore};

    #[test]
    fn boots_from_cache_filters_by_context_and_clears_hidden_selection() {
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work-teams".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("pers-icloud".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Personal,
                },
            ],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-1".into(),
                account_id: AccountId("work-teams".into()),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Work".into(),
                color_hex: "#F5C542".into(),
                enabled: true,
                writable: true,
            }],
            ..HubConfig::default()
        };

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let work_ev = UnifiedEvent {
            id: "ev-work".into(),
            ical_uid: None,
            title: "Sprint Planning".into(),
            start_epoch_secs: 100,
            end_epoch_secs: 200,
            source_accounts: vec![AccountId("work-teams".into())],
            meeting_links: vec![],
        };
        let personal_ev = UnifiedEvent {
            id: "ev-pers".into(),
            ical_uid: None,
            title: "Family Dinner".into(),
            start_epoch_secs: 300,
            end_epoch_secs: 400,
            source_accounts: vec![AccountId("pers-icloud".into())],
            meeting_links: vec![],
        };
        store.upsert_unified_event(&work_ev).expect("upsert work");
        store.upsert_unified_event(&personal_ev).expect("upsert personal");

        let mut hub = HubController::boot(config, Box::new(store)).expect("boot hub");
        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(hub.context_filter(), ContextFilter::All);
        assert_eq!(hub.calendar_view(), CalendarView::Week);
        assert_eq!(hub.visible_events().len(), 2);

        hub.select_event("ev-pers");
        assert_eq!(hub.selected_event().map(|e| e.id.as_str()), Some("ev-pers"));

        hub.set_context_filter(ContextFilter::Work);
        let visible = hub.visible_events();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "ev-work");
        assert_eq!(hub.selected_event(), None);

        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(hub.visible_events().len(), 1);
        assert_eq!(hub.visible_events()[0].id, "ev-pers");

        hub.set_section(HubSection::Chats);
        hub.set_calendar_view(CalendarView::Agenda);
        assert_eq!(hub.section(), HubSection::Chats);
        assert_eq!(hub.calendar_view(), CalendarView::Agenda);
    }
}
