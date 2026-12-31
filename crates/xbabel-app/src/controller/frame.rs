use super::*;

/// Persistent topbar **Live-Meeting / Call Pill** view model (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopbarLivePill {
    UpcomingMeeting {
        event_id: String,
        title: String,
        countdown_label: String,
        join_label: &'static str,
    },
    ActiveCall {
        account_id: AccountId,
        title: String,
        elapsed_label: String,
        muted: bool,
        mute_label: &'static str,
        hangup_label: &'static str,
        jump_label: &'static str,
    },
    ActiveStage {
        title: String,
        elapsed_label: String,
        muted: bool,
        mute_label: &'static str,
        leave_label: &'static str,
    },
}

/// Own presence avatar badge shown on the right end of the topbar (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopbarSelfBadge {
    pub initials: String,
    pub presence: PresenceStatus,
}

/// Visible **Today** target on the title bar. Shortcut `1` opens the same section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleBarTodayTarget {
    pub id: &'static str,
    pub label: String,
    pub shortcut_digit: char,
}

/// One browse job on the title-bar overflow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleBarOverflowJob {
    pub id: &'static str,
    pub label: String,
    pub icon: RailIcon,
    pub section: HubSection,
    pub shortcut_digit: char,
}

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
    /// Persistent topbar **Live-Meeting / Call Pill** view model.
    pub fn topbar_live_pill(&self, now: DateTime<Local>) -> Option<TopbarLivePill> {
        let now_secs = now.timestamp();
        if let Some(banner) = self
            .call
            .call_banner
            .as_ref()
            .filter(|banner| matches!(banner.state, CallState::Dialing | CallState::Connected))
        {
            let title = self
                .call
                .active_call_conversation_id
                .as_deref()
                .and_then(|cid| {
                    let account_id = self.call_chat_account(cid)?;
                    self.cached_conversations
                        .iter()
                        .find(|chat| chat.id == cid && chat.account_id == account_id)
                        .map(|chat| chat.title.clone())
                })
                .unwrap_or_else(|| self.account_display_name(&banner.account_id));
            let elapsed_secs = self
                .call
                .call_started_epoch_secs
                .map(|started| (now_secs - started).max(0))
                .unwrap_or(0);
            return Some(TopbarLivePill::ActiveCall {
                account_id: banner.account_id.clone(),
                title,
                elapsed_label: format_elapsed_duration(elapsed_secs),
                muted: self.call.call_muted,
                mute_label: self.call_mute_toggle_label(),
                hangup_label: self.calls_hangup_label(),
                jump_label: self.calls_back_to_call_label(),
            });
        }

        if let Some(stage) = &self.active_stage {
            let elapsed_secs = (now_secs - stage.started_epoch_secs).max(0);
            let mute_label = match (self.interface_language, stage.muted) {
                (InterfaceLanguage::German, true) => "Stumm aufheben",
                (InterfaceLanguage::German, false) => "Stummschalten",
                (InterfaceLanguage::English, true) => "Unmute",
                (InterfaceLanguage::English, false) => "Mute",
            };
            return Some(TopbarLivePill::ActiveStage {
                title: stage.title.clone(),
                elapsed_label: format_elapsed_duration(elapsed_secs),
                muted: stage.muted,
                mute_label,
                leave_label: self.meeting_stage_leave_label(),
            });
        }

        let day = now.date_naive();
        let mut events: Vec<&UnifiedEvent> = self
            .visible_events()
            .into_iter()
            .filter(|ev| {
                ev.all_day_date.is_none()
                    && event_local_date(ev) == Some(day)
                    && ev.end_epoch_secs > now_secs
                    && !ev.meeting_links.is_empty()
            })
            .collect();
        events.sort_by_key(|ev| ev.start_epoch_secs);
        let ev = events.into_iter().next()?;
        let diff_secs = ev.start_epoch_secs - now_secs;
        let countdown_label = format_meeting_countdown(diff_secs, self.interface_language);
        let join_label = match self.interface_language {
            InterfaceLanguage::German => "Beitreten",
            InterfaceLanguage::English => "Join",
        };
        Some(TopbarLivePill::UpcomingMeeting {
            event_id: ev.id.clone(),
            title: ev.title.clone(),
            countdown_label,
            join_label,
        })
    }

    /// Switch the active rail section using global `1`–`9` shortcuts when no text input is focused.
    pub fn switch_section_by_shortcut(&mut self, key: &str, text_input_focused: bool) -> bool {
        if text_input_focused {
            return false;
        }
        let target = match key {
            "1" => HubSection::Today,
            "2" => HubSection::Calendar,
            "3" => HubSection::Chats,
            "4" => HubSection::Groups,
            "5" => HubSection::Channels,
            "6" => HubSection::Personen,
            "7" => HubSection::Calls,
            "8" => HubSection::Drafts,
            "9" => HubSection::Settings,
            _ => return false,
        };
        self.set_section(target);
        true
    }

    /// The nine-icon rail is not painted. Browse jobs stay on the title bar and palette.
    pub fn rail_painted(&self) -> bool {
        false
    }

    /// Visible **Today** target on the title bar.
    pub fn title_bar_today_target(&self) -> TitleBarTodayTarget {
        TitleBarTodayTarget {
            id: "titlebar-today",
            label: self.rail_hover_name(HubSection::Today).to_string(),
            shortcut_digit: '1',
        }
    }

    /// The title-bar **Today** target opens **Today**.
    pub fn open_title_bar_today(&mut self) {
        self.set_section(HubSection::Today);
    }

    /// Title-bar overflow control label.
    pub fn title_bar_overflow_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Gehe zu",
            InterfaceLanguage::English => "Go",
        }
    }

    /// Calendar through Settings, in shortcut order, for the title-bar overflow.
    pub fn title_bar_overflow_jobs(&self) -> Vec<TitleBarOverflowJob> {
        self.area_rail()
            .into_iter()
            .filter_map(|entry| {
                let id = match entry.section {
                    HubSection::Today => return None,
                    HubSection::Calendar => "overflow-cal",
                    HubSection::Chats => "overflow-chats",
                    HubSection::Groups => "overflow-groups",
                    HubSection::Channels => "overflow-channels",
                    HubSection::Personen => "overflow-personen",
                    HubSection::Calls => "overflow-calls",
                    HubSection::Drafts => "overflow-drafts",
                    HubSection::Settings => "overflow-settings",
                };
                Some(TitleBarOverflowJob {
                    id,
                    label: entry.hover_name,
                    icon: entry.icon,
                    section: entry.section,
                    shortcut_digit: entry.shortcut_digit,
                })
            })
            .collect()
    }

    /// A title-bar overflow job opens that browse section.
    pub fn open_title_bar_overflow_job(&mut self, section: HubSection) {
        if section == HubSection::Today {
            return;
        }
        if section == HubSection::Personen {
            self.open_personen();
        } else {
            self.set_section(section);
        }
    }

    /// Own avatar initials and presence status for the right end of the topbar.
    pub fn topbar_self_badge(&self) -> TopbarSelfBadge {
        let primary = self.config.accounts.first();
        let initials = primary
            .filter(|account| !account.display_name.trim().is_empty())
            .map(|account| crate::surface::monogram(&account.display_name))
            .unwrap_or_else(|| "XB".into());
        let presence =
            if self.call.call_banner.as_ref().is_some_and(|banner| {
                matches!(banner.state, CallState::Dialing | CallState::Connected)
            }) || self.active_stage.is_some()
            {
                PresenceStatus::InCall
            } else {
                primary
                    .and_then(|account| self.presence_by_account.get(&account.id).copied())
                    .unwrap_or(PresenceStatus::Available)
            };
        TopbarSelfBadge { initials, presence }
    }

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

fn format_elapsed_duration(elapsed_secs: i64) -> String {
    let total = elapsed_secs.max(0) as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

fn format_meeting_countdown(diff_secs: i64, language: InterfaceLanguage) -> String {
    if diff_secs <= 0 {
        return match language {
            InterfaceLanguage::German => "Jetzt".into(),
            InterfaceLanguage::English => "Now".into(),
        };
    }
    let minutes = (diff_secs + 59) / 60;
    if minutes < 60 {
        return match language {
            InterfaceLanguage::German => format!("in {minutes} Min."),
            InterfaceLanguage::English => format!("in {minutes} min"),
        };
    }
    let hours = minutes / 60;
    let rem_min = minutes % 60;
    match (language, rem_min) {
        (InterfaceLanguage::German, 0) => format!("in {hours} Std."),
        (InterfaceLanguage::German, m) => format!("in {hours} Std. {m} Min."),
        (InterfaceLanguage::English, 0) => format!("in {hours}h"),
        (InterfaceLanguage::English, m) => format!("in {hours}h {m}m"),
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
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "bob".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Bob".into(),
            unread_count: 3,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.unread_count, Some(2));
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
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "personal-chat".into(),
            account_id: AccountId("personal".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Personal".into(),
            unread_count: 1,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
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
                invitation_calendar_id: None,
                invitation_scan: None,
                smtp_host: None,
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
                invitation_calendar_id: None,
                invitation_scan: None,
                smtp_host: None,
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

    #[test]
    fn topbar_live_pill_shows_upcoming_meeting_countdown_and_join_label() {
        use chrono::TimeZone;
        use xbabel_core::{MeetingLink, MeetingPlatform, UnifiedEvent};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let now = Local.with_ymd_and_hms(2026, 6, 15, 10, 0, 0).unwrap();
        let start = now.timestamp() + 12 * 60;
        let end = start + 30 * 60;
        hub.cached_events.push(UnifiedEvent {
            id: "ev-standup".into(),
            title: "Architektur-Sync".into(),
            start_epoch_secs: start,
            end_epoch_secs: end,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/sync".into(),
            }],
            ..UnifiedEvent::default()
        });

        assert_eq!(
            hub.topbar_live_pill(now),
            Some(TopbarLivePill::UpcomingMeeting {
                event_id: "ev-standup".into(),
                title: "Architektur-Sync".into(),
                countdown_label: "in 12 Min.".into(),
                join_label: "Beitreten",
            })
        );
    }

    #[test]
    fn topbar_live_pill_switches_to_active_call_with_elapsed_duration_and_controls() {
        use chrono::TimeZone;
        use xbabel_core::{AccountId, CallState, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit Teams".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let now = Local.with_ymd_and_hms(2026, 6, 15, 10, 5, 42).unwrap();
        hub.call.call_banner = Some(CallBanner {
            account_id: AccountId("work".into()),
            state: CallState::Connected,
        });
        hub.call.call_started_epoch_secs = Some(now.timestamp() - 195);
        hub.call.call_muted = true;

        assert_eq!(
            hub.topbar_live_pill(now),
            Some(TopbarLivePill::ActiveCall {
                account_id: AccountId("work".into()),
                title: "Arbeit Teams".into(),
                elapsed_label: "03:15".into(),
                muted: true,
                mute_label: "Stumm aufheben",
                hangup_label: "Auflegen",
                jump_label: "Zurück zum Call",
            })
        );
    }

    #[test]
    fn topbar_live_pill_switches_to_active_stage_when_meeting_stage_is_running() {
        use chrono::TimeZone;
        use xbabel_core::{MeetingLink, MeetingPlatform, UnifiedEvent};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let start = Local.with_ymd_and_hms(2026, 6, 15, 10, 0, 0).unwrap();
        hub.cached_events.push(UnifiedEvent {
            id: "ev-jitsi".into(),
            title: "Sprint Review".into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 3600,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/sprint-review".into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.join_event_meeting("ev-jitsi", start.timestamp())
            .expect("join stage");
        let later = Local.with_ymd_and_hms(2026, 6, 15, 10, 2, 5).unwrap();

        assert_eq!(
            hub.topbar_live_pill(later),
            Some(TopbarLivePill::ActiveStage {
                title: "Sprint Review".into(),
                elapsed_label: "02:05".into(),
                muted: false,
                mute_label: "Stummschalten",
                leave_label: "Verlassen",
            })
        );
    }

    #[test]
    fn rail_shortcut_digit_switches_section_when_no_text_input_is_focused() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        assert!(hub.switch_section_by_shortcut("2", false));
        assert_eq!(hub.section(), HubSection::Calendar);
        assert!(hub.switch_section_by_shortcut("3", false));
        assert_eq!(hub.section(), HubSection::Chats);
        assert!(hub.switch_section_by_shortcut("4", false));
        assert_eq!(hub.section(), HubSection::Groups);
        assert!(hub.switch_section_by_shortcut("5", false));
        assert_eq!(hub.section(), HubSection::Channels);
        assert!(hub.switch_section_by_shortcut("6", false));
        assert_eq!(hub.section(), HubSection::Personen);
        assert!(hub.switch_section_by_shortcut("7", false));
        assert_eq!(hub.section(), HubSection::Calls);
        assert!(hub.switch_section_by_shortcut("8", false));
        assert_eq!(hub.section(), HubSection::Drafts);
        assert!(hub.switch_section_by_shortcut("9", false));
        assert_eq!(hub.section(), HubSection::Settings);
        assert!(hub.switch_section_by_shortcut("1", false));
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn rail_shortcut_digit_is_ignored_when_text_input_is_focused() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        assert!(!hub.switch_section_by_shortcut("3", true));
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn area_rail_entries_carry_one_through_six_shortcut_digits() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let digits: Vec<char> = hub
            .area_rail()
            .into_iter()
            .map(|entry| entry.shortcut_digit)
            .collect();
        assert_eq!(digits, vec!['1', '2', '3', '4', '5', '6', '7', '8', '9']);
    }

    #[test]
    fn topbar_self_badge_derives_initials_and_presence_from_primary_account() {
        use xbabel_core::{AccountId, ContextKind, PresenceStatus, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Joe Weber".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.presence_by_account
            .insert(AccountId("work".into()), PresenceStatus::Busy);

        assert_eq!(
            hub.topbar_self_badge(),
            TopbarSelfBadge {
                initials: "JW".into(),
                presence: PresenceStatus::Busy,
            }
        );
    }
}
