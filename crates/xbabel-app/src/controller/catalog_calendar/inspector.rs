//! View data of the calendar event inspector: which **CalendarSource** holds the selected
//! **UnifiedEvent**, whether it is read-only, and the RSVP segments, in the active
//! **InterfaceLanguage**. The shell renders it in `ui_calendar/inspector.rs`.

use super::*;

/// One **CalendarSource** that holds the selected **UnifiedEvent**: its name and colour dot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectorSource {
    pub name: String,
    pub color_hex: String,
}

/// One value of the RSVP segmented control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RsvpSegment {
    pub status: RsvpStatus,
    pub label: &'static str,
    pub active: bool,
}

/// What the inspector shows for the selected **UnifiedEvent**. No iCal UID and no
/// **Provider** id: only what the user reads or acts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventInspector {
    pub sources: Vec<InspectorSource>,
    /// «Nur lesen» / «Read only» for a read-only **UnifiedEvent**; `None` for a writable one.
    pub read_only_badge: Option<&'static str>,
    /// «Zusagen | Vielleicht | Absagen»; empty for a read-only **UnifiedEvent** and for an
    /// **Invitation** event that does not name the owner.
    pub rsvp: Vec<RsvpSegment>,
    /// «Diese Einladung nennt dich nicht als Teilnehmer» for an **Invitation** event without an
    /// `ATTENDEE` that is the IMAP login; `None` otherwise.
    pub invitation_note: Option<&'static str>,
    /// «Antwort an den Organisator nicht gesendet: …» when the reply to the organizer of an
    /// **Invitation** event failed; the answer in the calendar stays.
    pub reply_error: Option<String>,
    /// «Antwort wird gesendet…» while the chosen answer runs in the background.
    pub answer_pending: Option<&'static str>,
}

impl HubController {
    /// Inspector view data of the selected **UnifiedEvent**, `None` when nothing is selected.
    pub fn event_inspector(&self) -> Option<EventInspector> {
        let event = self.selected_event()?;
        let sources = event
            .source_ids
            .iter()
            .filter_map(|id| self.config.calendar_sources.iter().find(|s| &s.id == id))
            .map(|source| InspectorSource {
                name: source.name.clone(),
                color_hex: source.color_hex.clone(),
            })
            .collect();
        let names_no_owner = self.invitation_names_no_owner(event);
        // A pending answer shows as chosen until its result lands.
        let answer = self
            .pending_answers
            .get(&event.id)
            .copied()
            .or(event.rsvp_status);
        let rsvp = if event.read_only || names_no_owner {
            Vec::new()
        } else {
            [
                (RsvpStatus::Accepted, self.calendar_rsvp_yes()),
                (RsvpStatus::Tentative, self.calendar_rsvp_maybe()),
                (RsvpStatus::Declined, self.calendar_rsvp_no()),
            ]
            .into_iter()
            .map(|(status, label)| RsvpSegment {
                status,
                label,
                active: answer == Some(status),
            })
            .collect()
        };
        let invitation_note = names_no_owner.then(|| self.calendar_invitation_not_named());
        Some(EventInspector {
            sources,
            rsvp,
            invitation_note,
            reply_error: self.invitation_reply_error(event),
            answer_pending: self
                .pending_answers
                .contains_key(&event.id)
                .then(|| self.phrase("Antwort wird gesendet…", "Sending answer…")),
            read_only_badge: event
                .read_only
                .then(|| self.phrase("Nur lesen", "Read only")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn source(id: &str, account: &str, name: &str, color_hex: &str) -> CalendarSourceConfig {
        CalendarSourceConfig {
            id: id.into(),
            account_id: AccountId(account.into()),
            kind: CalendarSourceKind::IcsFeed,
            context: ContextKind::Work,
            name: name.into(),
            color_hex: color_hex.into(),
            enabled: true,
            writable: true,
            url: String::new(),
            username: None,
        }
    }

    fn hub_in(language: &str) -> HubController {
        let config = HubConfig {
            calendar_sources: vec![
                source("src-work", "teams:org:4", "Arbeit", "#2DD4BF"),
                source("src-home", "google:personal:1", "Familie", "#F59E0B"),
            ],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language(language);
        hub
    }

    fn select(hub: &mut HubController, event: UnifiedEvent) {
        let id = event.id.clone();
        hub.cached_events.push(event);
        hub.select_event(&id);
    }

    fn standup() -> UnifiedEvent {
        UnifiedEvent {
            id: "ev-1".into(),
            ical_uid: Some("040000008200E00074C5B7101A82E008@outlook".into()),
            title: "Standup".into(),
            start_epoch_secs: 1_781_490_600,
            end_epoch_secs: 1_781_492_400,
            source_accounts: vec![AccountId("teams:org:4".into())],
            source_ids: vec!["src-work".into()],
            ..UnifiedEvent::default()
        }
    }

    #[test]
    fn inspector_names_the_calendar_source_and_its_colour_not_the_provider_id() {
        let mut hub = hub_in("de");
        select(&mut hub, standup());
        let inspector = hub.event_inspector().expect("selected event");
        assert_eq!(
            inspector.sources,
            vec![InspectorSource {
                name: "Arbeit".into(),
                color_hex: "#2DD4BF".into(),
            }]
        );
    }

    #[test]
    fn read_only_event_carries_a_localized_read_only_badge() {
        let mut hub = hub_in("de");
        select(
            &mut hub,
            UnifiedEvent {
                read_only: true,
                ..standup()
            },
        );
        assert_eq!(
            hub.event_inspector().expect("selected").read_only_badge,
            Some("Nur lesen")
        );
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.event_inspector().expect("selected").read_only_badge,
            Some("Read only")
        );
    }

    #[test]
    fn writable_event_has_no_status_badge() {
        let mut hub = hub_in("en");
        select(&mut hub, standup());
        assert_eq!(
            hub.event_inspector().expect("selected").read_only_badge,
            None
        );
    }

    #[test]
    fn inspector_view_data_has_no_ical_uid_and_no_inspector_label() {
        let mut hub = hub_in("en");
        select(&mut hub, standup());
        let shown = format!("{:?}", hub.event_inspector().expect("selected"));
        assert!(
            !shown.contains("040000008200E00074C5B7101A82E008"),
            "{shown}"
        );
        assert!(!shown.contains("iCal"), "{shown}");
        assert!(!shown.contains("INSPECTOR"), "{shown}");
        assert!(!shown.contains("teams:org:4"), "{shown}");
    }

    #[test]
    fn rsvp_offers_three_localized_segments_with_the_answer_active() {
        let mut hub = hub_in("de");
        select(
            &mut hub,
            UnifiedEvent {
                rsvp_status: Some(RsvpStatus::Tentative),
                ..standup()
            },
        );
        let rsvp = hub.event_inspector().expect("selected").rsvp;
        assert_eq!(
            rsvp,
            vec![
                RsvpSegment {
                    status: RsvpStatus::Accepted,
                    label: "Zusagen",
                    active: false
                },
                RsvpSegment {
                    status: RsvpStatus::Tentative,
                    label: "Vielleicht",
                    active: true
                },
                RsvpSegment {
                    status: RsvpStatus::Declined,
                    label: "Absagen",
                    active: false
                },
            ]
        );
        hub.resolve_interface_language("en");
        let labels: Vec<_> = hub
            .event_inspector()
            .expect("selected")
            .rsvp
            .iter()
            .map(|segment| segment.label)
            .collect();
        assert_eq!(labels, vec!["Accept", "Maybe", "Decline"]);
    }
}
