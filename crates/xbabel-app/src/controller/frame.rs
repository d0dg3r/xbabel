use super::*;

/// Compact **Account** / source health counts for the left rail footer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct RailHealthSummary {
    pub account_count: usize,
    pub source_count: usize,
    pub enabled_source_count: usize,
    pub warning_count: usize,
}

impl HubController {
    /// Whether the right-hand Calendar Inspector belongs in the shell for the active section.
    ///
    /// True only on **Calendar**. **Today** keeps its own inline inspector; **Settings**,
    /// Chats, Calls, and Drafts hide the docked column so the stage owns the remaining width.
    pub fn calendar_inspector_visible(&self) -> bool {
        self.section == HubSection::Calendar
    }

    /// Compact **Account** and source health counts for the left rail footer.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn rail_health_summary(&self) -> RailHealthSummary {
        let calendar = self.config.calendar_sources.iter();
        let mail = self.config.mail_sources.iter();
        let address_books = self.config.address_book_sources.iter();
        let source_count = self.config.calendar_sources.len()
            + self.config.mail_sources.len()
            + self.config.address_book_sources.len();
        let enabled_source_count = calendar.filter(|source| source.enabled).count()
            + mail.filter(|source| source.enabled).count()
            + address_books.filter(|source| source.enabled).count();
        RailHealthSummary {
            account_count: self.settings_account_count(),
            source_count,
            enabled_source_count,
            warning_count: self.last_sync_errors.len(),
        }
    }

    /// First line of the rail health footer in the active **InterfaceLanguage**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn rail_health_account_line(&self) -> String {
        let count = self.rail_health_summary().account_count;
        match self.interface_language {
            InterfaceLanguage::German => match count {
                1 => "1 Konto eingerichtet".into(),
                n => format!("{n} Konten eingerichtet"),
            },
            InterfaceLanguage::English => match count {
                1 => "1 account configured".into(),
                n => format!("{n} accounts configured"),
            },
        }
    }

    /// Second line of the rail health footer in the active **InterfaceLanguage**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn rail_health_sources_line(&self) -> String {
        let summary = self.rail_health_summary();
        match self.interface_language {
            InterfaceLanguage::German => {
                let warn = match summary.warning_count {
                    1 => "1 Warnung".to_string(),
                    n => format!("{n} Warnungen"),
                };
                format!(
                    "{} Quellen ({} aktiv) · {warn}",
                    summary.source_count, summary.enabled_source_count
                )
            }
            InterfaceLanguage::English => {
                let warn = match summary.warning_count {
                    1 => "1 warning".to_string(),
                    n => format!("{n} warnings"),
                };
                format!(
                    "{} sources ({} active) · {warn}",
                    summary.source_count, summary.enabled_source_count
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    #[test]
    fn settings_hides_the_calendar_inspector() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Settings);

        assert!(!hub.calendar_inspector_visible());
    }

    #[test]
    fn calendar_shows_the_calendar_inspector() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Calendar);

        assert!(hub.calendar_inspector_visible());
    }

    #[test]
    fn chats_hides_the_calendar_inspector() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Chats);

        assert!(!hub.calendar_inspector_visible());
    }

    #[test]
    fn calls_hides_the_calendar_inspector() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Calls);

        assert!(!hub.calendar_inspector_visible());
    }

    #[test]
    fn drafts_hides_the_calendar_inspector() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            babelfish: xbabel_store::BabelfishConfig {
                enabled: true,
                ..xbabel_store::BabelfishConfig::default()
            },
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_section(HubSection::Drafts);

        assert!(!hub.calendar_inspector_visible());
    }

    #[test]
    fn today_hides_the_docked_calendar_inspector() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        assert_eq!(hub.section(), HubSection::Today);
        assert!(!hub.calendar_inspector_visible());
    }

    #[test]
    fn english_chats_rail_omits_soon() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.hover_name, "Chats");
    }

    #[test]
    fn english_calls_rail_omits_soon() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let calls = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Calls)
            .expect("calls rail");
        assert_eq!(calls.hover_name, "Calls");
    }

    #[test]
    fn german_chats_rail_omits_bald() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.hover_name, "Chats");
    }

    #[test]
    fn german_calls_rail_omits_bald() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let calls = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Calls)
            .expect("calls rail");
        assert_eq!(calls.hover_name, "Calls");
    }

    #[test]
    fn chats_rail_shows_unread_conversation_count_when_greater_than_zero() {
        use xbabel_core::{AccountId, ContextKind, ConversationKind, ConversationSummary};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.cached_conversations.push(ConversationSummary {
            id: "ada".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 2,
            latest_line: String::new(),
            presence: None,
            direct_participant_email: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "bob".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Bob".into(),
            unread_count: 3,
            latest_line: String::new(),
            presence: None,
            direct_participant_email: None,
        });
        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.unread_count, Some(5));
        assert_eq!(chats.hover_name, "Chats");
    }

    #[test]
    fn chats_rail_unread_count_follows_the_active_context() {
        use xbabel_core::{
            AccountId, ContextFilter, ContextKind, ConversationKind, ConversationSummary,
        };

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.cached_conversations.push(ConversationSummary {
            id: "work-chat".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Work".into(),
            unread_count: 4,
            latest_line: String::new(),
            presence: None,
            direct_participant_email: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "personal-chat".into(),
            account_id: AccountId("personal".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Personal".into(),
            unread_count: 1,
            latest_line: String::new(),
            presence: None,
            direct_participant_email: None,
        });
        hub.set_context_filter(ContextFilter::Personal);
        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.unread_count, Some(1));
        assert_eq!(chats.hover_name, "Chats");
    }

    #[test]
    fn empty_hub_exposes_a_zero_rail_health_summary() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(
            hub.rail_health_summary(),
            RailHealthSummary {
                account_count: 0,
                source_count: 0,
                enabled_source_count: 0,
                warning_count: 0,
            }
        );
    }

    #[test]
    fn rail_health_summary_counts_configured_accounts() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.rail_health_summary().account_count, 2);
    }

    #[test]
    fn rail_health_account_count_includes_orphan_studio_accounts() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, MailSourceConfig,
            MailSourceKind,
        };

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-ics-1".into(),
                account_id: AccountId("ics-orphan".into()),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Personal,
                name: "Feiertage ZH".into(),
                color_hex: "#475569".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/zh.ics".into(),
                username: None,
            }],
            mail_sources: vec![MailSourceConfig {
                id: "src-imap-1".into(),
                account_id: AccountId("imap-orphan".into()),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "IMAP Postfach".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
            }],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.settings_account_count(), 2);
        assert_eq!(hub.rail_health_summary().account_count, 2);
    }

    #[test]
    fn rail_health_summary_counts_total_and_enabled_sources() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, MailSourceConfig,
            MailSourceKind,
        };

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "cal-1".into(),
                    account_id: AccountId("work".into()),
                    kind: CalendarSourceKind::CalDav,
                    context: ContextKind::Work,
                    name: "Work".into(),
                    color_hex: "#F5C542".into(),
                    enabled: true,
                    writable: true,
                    url: "https://example.lan/cal".into(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "cal-2".into(),
                    account_id: AccountId("work".into()),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Work,
                    name: "ICS".into(),
                    color_hex: "#93C5FD".into(),
                    enabled: false,
                    writable: false,
                    url: "https://example.lan/ics".into(),
                    username: None,
                },
            ],
            mail_sources: vec![MailSourceConfig {
                id: "mail-1".into(),
                account_id: AccountId("work".into()),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Inbox".into(),
                enabled: true,
                url: "mail.example.lan".into(),
                username: Some("joe".into()),
                imap_port: None,
            }],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let summary = hub.rail_health_summary();
        assert_eq!(summary.source_count, 3);
        assert_eq!(summary.enabled_source_count, 2);
    }

    #[test]
    fn rail_health_summary_counts_sync_warnings() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.last_sync_errors.push(SourceSyncError {
            source_id: "cal-1".into(),
            source_name: "Work".into(),
            message: "unreachable".into(),
        });
        hub.last_sync_errors.push(SourceSyncError {
            source_id: "cal-2".into(),
            source_name: "ICS".into(),
            message: "auth failed".into(),
        });
        assert_eq!(hub.rail_health_summary().warning_count, 2);
    }

    #[test]
    fn english_rail_health_account_line_names_configured_accounts() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.rail_health_account_line(), "1 account configured");
    }

    #[test]
    fn german_rail_health_account_line_uses_swiss_spelling() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.rail_health_account_line(), "2 Konten eingerichtet");
    }

    #[test]
    fn english_rail_health_sources_line_names_sources_and_warnings() {
        use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: "cal-1".into(),
                account_id: AccountId("work".into()),
                kind: CalendarSourceKind::CalDav,
                context: ContextKind::Work,
                name: "Work".into(),
                color_hex: "#F5C542".into(),
                enabled: true,
                writable: true,
                url: "https://example.lan/cal".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.last_sync_errors.push(SourceSyncError {
            source_id: "cal-1".into(),
            source_name: "Work".into(),
            message: "unreachable".into(),
        });
        assert_eq!(
            hub.rail_health_sources_line(),
            "1 sources (1 active) · 1 warning"
        );
    }

    #[test]
    fn german_rail_health_sources_line_uses_swiss_spelling() {
        use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: "cal-1".into(),
                account_id: AccountId("work".into()),
                kind: CalendarSourceKind::CalDav,
                context: ContextKind::Work,
                name: "Work".into(),
                color_hex: "#F5C542".into(),
                enabled: true,
                writable: true,
                url: "https://example.lan/cal".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.last_sync_errors.push(SourceSyncError {
            source_id: "cal-1".into(),
            source_name: "Work".into(),
            message: "unreachable".into(),
        });
        assert_eq!(
            hub.rail_health_sources_line(),
            "1 Quellen (1 aktiv) · 1 Warnung"
        );
    }
}
