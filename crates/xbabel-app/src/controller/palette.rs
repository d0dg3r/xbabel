use super::*;

impl HubController {
    pub fn search_palette(&self, query: &str) -> Result<Vec<PaletteItem>, StoreError> {
        let trimmed = query.trim();
        let needle = trimmed.to_lowercase();

        let catalog: [(
            &'static str,
            &'static str,
            &'static str,
            &'static str,
            QuickCommand,
        ); 7] = [
            (
                "cmd-new-event",
                "Neuer Termin",
                "Kalender · New Event",
                "neuer termin new event create erstellen",
                QuickCommand::NewEvent,
            ),
            (
                "cmd-join-next",
                "Nächstes Meeting beitreten",
                "Smart-Join · Join Next",
                "naechstes nächstes meeting join beitreten call stage",
                QuickCommand::JoinNextMeeting,
            ),
            (
                "cmd-sync-now",
                "Kalender jetzt syncen",
                "Sync Now",
                "sync aktualisieren refresh kalender",
                QuickCommand::SyncNow,
            ),
            (
                "cmd-jump-today",
                "Heute anzeigen",
                "Navigation · Jump Today",
                "heute today jump",
                QuickCommand::JumpToday,
            ),
            (
                "cmd-ctx-all",
                "Kontext: Alle",
                "Switch Context",
                "kontext context alle all switch",
                QuickCommand::SwitchContext(ContextFilter::All),
            ),
            (
                "cmd-ctx-work",
                "Kontext: Arbeit",
                "Switch Context",
                "kontext context arbeit work switch",
                QuickCommand::SwitchContext(ContextFilter::Work),
            ),
            (
                "cmd-ctx-personal",
                "Kontext: Privat",
                "Switch Context",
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
                results.push(event_to_palette_item(&ev));
            }
        } else {
            for ev in event_candidates.drain(..) {
                results.push(event_to_palette_item(&ev));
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
                        ProviderError::new(format!("Termin '{event_id}' nicht sichtbar"))
                    })?;
                if let Some(date) = event_local_date(&ev) {
                    self.anchor_date = date;
                }
                self.section = HubSection::Calendar;
                self.select_event(event_id);
                Ok(PaletteOutcome::JumpedToEvent(event_id.clone()))
            }
            PaletteItem::Command { action, .. } => match action {
                QuickCommand::NewEvent => {
                    self.section = HubSection::Calendar;
                    Ok(PaletteOutcome::OpenNewEventEditor)
                }
                QuickCommand::SyncNow => Ok(PaletteOutcome::TriggerSync),
                QuickCommand::JumpToday => {
                    self.section = HubSection::Calendar;
                    self.jump_today();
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
                    self.section = HubSection::Calendar;
                    self.select_event(&next.id);
                    self.join_event_meeting(&next.id, now_epoch_secs)?;
                    Ok(PaletteOutcome::JoinedMeeting(next.id))
                }
            },
        }
    }
}
