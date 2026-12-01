use super::*;

impl HubController {
    pub fn search_palette(&self, query: &str) -> Result<Vec<PaletteItem>, StoreError> {
        let trimmed = query.trim();
        let needle = trimmed.to_lowercase();
        let new_event = match self.interface_language {
            InterfaceLanguage::German => "Neuer Termin",
            InterfaceLanguage::English => "New event",
        };
        let join_next = match self.interface_language {
            InterfaceLanguage::German => "Nächstes Meeting beitreten",
            InterfaceLanguage::English => "Join next meeting",
        };
        let jump_today = match self.interface_language {
            InterfaceLanguage::German => "Heute",
            InterfaceLanguage::English => "Today",
        };
        let sync_now = match self.interface_language {
            InterfaceLanguage::German => "Kalender jetzt syncen",
            InterfaceLanguage::English => "Sync calendar now",
        };
        let context_all = match self.interface_language {
            InterfaceLanguage::German => "Kontext: Alle",
            InterfaceLanguage::English => "Context: All",
        };
        let context_work = match self.interface_language {
            InterfaceLanguage::German => "Kontext: Arbeit",
            InterfaceLanguage::English => "Context: Work",
        };
        let context_personal = match self.interface_language {
            InterfaceLanguage::German => "Kontext: Privat",
            InterfaceLanguage::English => "Context: Personal",
        };
        let new_event_hint = match self.interface_language {
            InterfaceLanguage::German => "Kalender · Neuer Termin",
            InterfaceLanguage::English => "Calendar · New event",
        };
        let join_next_hint = match self.interface_language {
            InterfaceLanguage::German => "Smart-Join · Nächstes Meeting",
            InterfaceLanguage::English => "Smart-Join · Join Next",
        };
        let sync_hint = match self.interface_language {
            InterfaceLanguage::German => "Jetzt synchronisieren",
            InterfaceLanguage::English => "Sync Now",
        };
        let today_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Heute",
            InterfaceLanguage::English => "Navigation · Today",
        };
        let context_hint = match self.interface_language {
            InterfaceLanguage::German => "Kontext wechseln",
            InterfaceLanguage::English => "Switch Context",
        };

        let catalog: [(
            &'static str,
            &'static str,
            &'static str,
            &'static str,
            QuickCommand,
        ); 7] = [
            (
                "cmd-new-event",
                new_event,
                new_event_hint,
                "neuer termin new event create erstellen",
                QuickCommand::NewEvent,
            ),
            (
                "cmd-join-next",
                join_next,
                join_next_hint,
                "naechstes nächstes meeting join beitreten call stage",
                QuickCommand::JoinNextMeeting,
            ),
            (
                "cmd-sync-now",
                sync_now,
                sync_hint,
                "sync aktualisieren refresh kalender",
                QuickCommand::SyncNow,
            ),
            (
                "cmd-jump-today",
                jump_today,
                today_hint,
                "heute today jump",
                QuickCommand::JumpToday,
            ),
            (
                "cmd-ctx-all",
                context_all,
                context_hint,
                "kontext context alle all switch",
                QuickCommand::SwitchContext(ContextFilter::All),
            ),
            (
                "cmd-ctx-work",
                context_work,
                context_hint,
                "kontext context arbeit work switch",
                QuickCommand::SwitchContext(ContextFilter::Work),
            ),
            (
                "cmd-ctx-personal",
                context_personal,
                context_hint,
                "kontext context privat personal switch",
                QuickCommand::SwitchContext(ContextFilter::Personal),
            ),
        ];

        let mut command_items: Vec<PaletteItem> = catalog
            .into_iter()
            .filter(|(_, label, hint, keywords, _)| {
                needle.is_empty()
                    || label.to_lowercase().contains(&needle)
                    || hint.to_lowercase().contains(&needle)
                    || keywords.contains(&needle)
            })
            .map(|(id, label, hint, _, action)| PaletteItem::Command {
                id,
                label,
                hint,
                action,
            })
            .collect();

        let account_contexts = self.account_context_map();
        let disabled_sources = self.disabled_source_set();
        let known_sources = self.known_source_set();

        let mut event_candidates: Vec<UnifiedEvent> = if trimmed.is_empty() {
            let now_secs = Utc::now().timestamp();
            let mut upcoming: Vec<UnifiedEvent> = self
                .cached_events
                .iter()
                .filter(|ev| ev.end_epoch_secs >= now_secs)
                .filter(|ev| {
                    self.event_visible_with_lookup(
                        ev,
                        &account_contexts,
                        &disabled_sources,
                        &known_sources,
                    )
                })
                .cloned()
                .collect();
            upcoming.sort_by_key(|ev| ev.start_epoch_secs);
            if upcoming.is_empty() {
                upcoming = self
                    .cached_events
                    .iter()
                    .filter(|ev| {
                        self.event_visible_with_lookup(
                            ev,
                            &account_contexts,
                            &disabled_sources,
                            &known_sources,
                        )
                    })
                    .cloned()
                    .collect();
                upcoming.sort_by_key(|ev| std::cmp::Reverse(ev.start_epoch_secs));
            }
            upcoming.truncate(6);
            upcoming
        } else {
            let mut hits: Vec<UnifiedEvent> = self
                .store
                .search_events(trimmed)?
                .into_iter()
                .filter(|ev| {
                    self.event_visible_with_lookup(
                        ev,
                        &account_contexts,
                        &disabled_sources,
                        &known_sources,
                    )
                })
                .collect();
            hits.sort_by_key(|ev| {
                let lower = ev.title.to_lowercase();
                let rank = if lower == needle {
                    0u8
                } else if lower.starts_with(&needle) {
                    1u8
                } else {
                    2u8
                };
                (rank, ev.start_epoch_secs)
            });
            hits.truncate(12);
            hits
        };

        let mut results = Vec::new();
        if trimmed.is_empty() {
            results.append(&mut command_items);
            for ev in event_candidates.drain(..) {
                results.push(event_to_palette_item(self, &ev));
            }
        } else {
            for ev in event_candidates.drain(..) {
                results.push(event_to_palette_item(self, &ev));
            }
            results.append(&mut command_items);
        }
        Ok(results)
    }
    pub fn execute_palette_item(
        &mut self,
        item: &PaletteItem,
        now_epoch_secs: i64,
    ) -> Result<PaletteOutcome, ProviderError> {
        match item {
            PaletteItem::Event { event_id, .. } => {
                let ev = self
                    .visible_events()
                    .into_iter()
                    .find(|ev| &ev.id == event_id)
                    .cloned()
                    .ok_or_else(|| {
                        ProviderError::new(match self.interface_language {
                            InterfaceLanguage::German => {
                                format!("Termin '{event_id}' nicht sichtbar")
                            }
                            InterfaceLanguage::English => {
                                format!("Event '{event_id}' is not visible")
                            }
                        })
                    })?;
                if let Some(date) = event_local_date(&ev) {
                    self.anchor_date = date;
                }
                self.set_section(HubSection::Calendar);
                self.select_event(event_id);
                Ok(PaletteOutcome::JumpedToEvent(event_id.clone()))
            }
            PaletteItem::Command { action, .. } => match action {
                QuickCommand::NewEvent => {
                    self.set_section(HubSection::Calendar);
                    Ok(PaletteOutcome::OpenNewEventEditor)
                }
                QuickCommand::SyncNow => Ok(PaletteOutcome::TriggerSync),
                QuickCommand::JumpToday => {
                    self.set_section(HubSection::Today);
                    Ok(PaletteOutcome::JumpedToday)
                }
                QuickCommand::SwitchContext(filter) => {
                    self.set_context_filter(*filter);
                    Ok(PaletteOutcome::SwitchedContext(*filter))
                }
                QuickCommand::JoinNextMeeting => {
                    let mut upcoming: Vec<UnifiedEvent> = self
                        .visible_events()
                        .into_iter()
                        .filter(|ev| {
                            ev.end_epoch_secs >= now_epoch_secs && !ev.meeting_links.is_empty()
                        })
                        .cloned()
                        .collect();
                    upcoming.sort_by_key(|ev| ev.start_epoch_secs);
                    let Some(next) = upcoming.into_iter().next() else {
                        return Ok(PaletteOutcome::NoNextMeeting);
                    };
                    if let Some(date) = event_local_date(&next) {
                        self.anchor_date = date;
                    }
                    self.set_section(HubSection::Calendar);
                    self.select_event(&next.id);
                    self.join_event_meeting(&next.id, now_epoch_secs)?;
                    Ok(PaletteOutcome::JoinedMeeting(next.id))
                }
            },
        }
    }

    pub fn palette_no_next_meeting(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein anstehendes Meeting mit Link gefunden.",
            InterfaceLanguage::English => "No upcoming meeting with a link found.",
        }
    }
    pub fn palette_event_badge(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Termin",
            InterfaceLanguage::English => "Event",
        }
    }
    pub fn palette_meeting_badge(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Meeting",
        }
    }
    pub fn palette_command_badge(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Befehl",
            InterfaceLanguage::English => "Command",
        }
    }
    pub fn palette_empty(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Keine passenden Termine oder Befehle im Offline-Cache gefunden."
            }
            InterfaceLanguage::English => "No matching events or commands in the offline cache.",
        }
    }
    pub fn palette_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Termine durchsuchen oder Befehl eingeben…",
            InterfaceLanguage::English => "Search events or enter a command…",
        }
    }
    pub fn palette_title(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Befehlspalette & Offline-Suche",
            InterfaceLanguage::English => "Command palette & offline search",
        }
    }
    pub fn palette_key_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "↑/↓ navigieren · Enter ausführen · Esc schliessen",
            InterfaceLanguage::English => "↑/↓ navigate · Enter to run · Esc to close",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn command_label(hub: &HubController, action: QuickCommand) -> String {
        hub.search_palette("")
            .expect("palette")
            .into_iter()
            .find_map(|item| match item {
                PaletteItem::Command {
                    action: found,
                    label,
                    ..
                } if found == action => Some(label.to_string()),
                _ => None,
            })
            .expect("command")
    }

    fn command_hint(hub: &HubController, action: QuickCommand) -> String {
        hub.search_palette("")
            .expect("palette")
            .into_iter()
            .find_map(|item| match item {
                PaletteItem::Command {
                    action: found,
                    hint,
                    ..
                } if found == action => Some(hint.to_string()),
                _ => None,
            })
            .expect("command")
    }

    #[test]
    fn english_palette_names_the_new_event_command() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(command_label(&hub, QuickCommand::NewEvent), "New event");
    }

    #[test]
    fn english_palette_names_join_next_meeting() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::JoinNextMeeting),
            "Join next meeting"
        );
    }

    #[test]
    fn english_palette_names_today() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(command_label(&hub, QuickCommand::JumpToday), "Today");
    }

    #[test]
    fn english_palette_names_sync_now() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::SyncNow),
            "Sync calendar now"
        );
    }

    #[test]
    fn english_palette_names_the_all_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::SwitchContext(ContextFilter::All)),
            "Context: All"
        );
    }

    #[test]
    fn english_palette_names_the_work_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::SwitchContext(ContextFilter::Work)),
            "Context: Work"
        );
    }

    #[test]
    fn english_palette_names_the_personal_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::SwitchContext(ContextFilter::Personal)),
            "Context: Personal"
        );
    }

    #[test]
    fn german_palette_keys_use_swiss_spelling() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.palette_key_hint(),
            "↑/↓ navigieren · Enter ausführen · Esc schliessen"
        );
    }

    #[test]
    fn english_palette_keys_name_the_keys() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.palette_key_hint(),
            "↑/↓ navigate · Enter to run · Esc to close"
        );
    }

    #[test]
    fn english_palette_titles_the_command_palette() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.palette_title(), "Command palette & offline search");
    }

    #[test]
    fn german_palette_titles_the_command_palette() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.palette_title(), "Befehlspalette & Offline-Suche");
    }

    #[test]
    fn english_palette_empty_state_names_the_offline_cache() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.palette_empty(),
            "No matching events or commands in the offline cache."
        );
    }

    #[test]
    fn german_palette_empty_state_names_the_offline_cache() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.palette_empty(),
            "Keine passenden Termine oder Befehle im Offline-Cache gefunden."
        );
    }

    #[test]
    fn english_palette_marks_a_command() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.palette_command_badge(), "Command");
    }

    #[test]
    fn german_palette_marks_a_command() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.palette_command_badge(), "Befehl");
    }

    #[test]
    fn german_palette_keeps_the_meeting_badge() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.palette_meeting_badge(), "Meeting");
    }

    #[test]
    fn english_palette_marks_an_event() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.palette_event_badge(), "Event");
    }

    #[test]
    fn german_palette_marks_a_termin() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.palette_event_badge(), "Termin");
    }

    #[test]
    fn english_new_event_hint_names_the_calendar() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_hint(&hub, QuickCommand::NewEvent),
            "Calendar · New event"
        );
    }

    #[test]
    fn german_new_event_hint_stays_in_german() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::NewEvent),
            "Kalender · Neuer Termin"
        );
    }

    #[test]
    fn german_join_next_hint_keeps_smart_join() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::JoinNextMeeting),
            "Smart-Join · Nächstes Meeting"
        );
    }

    #[test]
    fn german_sync_hint_is_german() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::SyncNow),
            "Jetzt synchronisieren"
        );
    }

    #[test]
    fn german_today_hint_names_heute() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::JumpToday),
            "Navigation · Heute"
        );
    }

    #[test]
    fn english_today_hint_names_today() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_hint(&hub, QuickCommand::JumpToday),
            "Navigation · Today"
        );
    }

    #[test]
    fn german_context_hint_names_kontext() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::SwitchContext(ContextFilter::Work)),
            "Kontext wechseln"
        );
    }

    #[test]
    fn english_palette_explains_a_missing_next_meeting() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.palette_no_next_meeting(),
            "No upcoming meeting with a link found."
        );
    }

    #[test]
    fn german_palette_explains_a_missing_next_meeting() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.palette_no_next_meeting(),
            "Kein anstehendes Meeting mit Link gefunden."
        );
    }

    #[test]
    fn english_palette_placeholder_invites_a_search_or_a_command() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.palette_placeholder(),
            "Search events or enter a command…"
        );
    }

    #[test]
    fn english_palette_names_a_hidden_event() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let item = PaletteItem::Event {
            event_id: "missing".into(),
            title: "Missing".into(),
            subtitle: String::new(),
            has_meeting_link: false,
        };
        let err = hub
            .execute_palette_item(&item, 0)
            .expect_err("hidden event");
        assert_eq!(err.to_string(), "Event 'missing' is not visible");
    }

    #[test]
    fn english_palette_labels_an_all_day_event_all_day() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.cached_events.push(UnifiedEvent {
            id: "feiertag".into(),
            title: "Feiertag".into(),
            all_day_date: Some("2026-10-09".into()),
            ..UnifiedEvent::default()
        });
        let subtitle = hub
            .search_palette("")
            .expect("palette")
            .into_iter()
            .find_map(|item| match item {
                PaletteItem::Event { subtitle, .. } => Some(subtitle),
                _ => None,
            })
            .expect("all-day event");
        assert_eq!(subtitle, "All day (9 Oct 2026)");
    }

    #[test]
    fn changing_language_updates_palette_commands_immediately() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(command_label(&hub, QuickCommand::NewEvent), "Neuer Termin");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(command_label(&hub, QuickCommand::NewEvent), "New event");
    }
}
