use super::*;

#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallsFront {
    History,
    Cockpit,
}

#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallHistoryDirection {
    Incoming,
    Outgoing,
}

#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CallHistoryFilter {
    #[default]
    All,
    Missed,
    Incoming,
    Outgoing,
}

#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallHistoryRow {
    pub direction: CallHistoryDirection,
    /// `PhoneOutgoing`, `PhoneIncoming`, or `PhoneMissed`; `direction_label` is its tooltip.
    pub direction_icon: crate::surface::LucideIcon,
    pub direction_label: String,
    pub counterpart: String,
    pub time: String,
    pub duration: String,
    /// The **Provider** micro-icon; the row never shows the **Account** label.
    pub provider_micro_icon: crate::surface::ProviderMicroIcon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StoredCall {
    account_id: AccountId,
    context: ContextKind,
    direction: CallHistoryDirection,
    missed: bool,
    counterpart: String,
    started_at_epoch_secs: i64,
    duration_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct OpenCall {
    account_id: AccountId,
    context: ContextKind,
    direction: CallHistoryDirection,
    counterpart: String,
    started_at_epoch_secs: i64,
    answered: bool,
}

#[derive(Debug, Default)]
pub(super) struct CallHistoryBook {
    rows: Vec<StoredCall>,
    open: Vec<OpenCall>,
    filter: CallHistoryFilter,
    clock: Option<i64>,
}

impl HubController {
    /// Idle **Calls** shows history. A **Call** that is up keeps the cockpit in front.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn calls_front(&self) -> CallsFront {
        if self.active_call_account().is_some() {
            CallsFront::Cockpit
        } else {
            CallsFront::History
        }
    }

    /// Past **Call**s in the active **Context**, newest first.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_history(&self) -> Vec<CallHistoryRow> {
        self.call_history
            .rows
            .iter()
            .filter(|row| self.call_history_row_visible(row))
            .rev()
            .map(|row| CallHistoryRow {
                direction: row.direction,
                direction_icon: match (row.missed, row.direction) {
                    (true, _) => crate::surface::LucideIcon::PhoneMissed,
                    (false, CallHistoryDirection::Incoming) => {
                        crate::surface::LucideIcon::PhoneIncoming
                    }
                    (false, CallHistoryDirection::Outgoing) => {
                        crate::surface::LucideIcon::PhoneOutgoing
                    }
                },
                direction_label: self.call_history_direction_label(row.direction, row.missed),
                counterpart: row.counterpart.clone(),
                time: self.format_call_history_time(row.started_at_epoch_secs),
                duration: format_call_duration(row.duration_secs),
                provider_micro_icon: crate::surface::provider_micro_icon(
                    &self.provider_of_account(&row.account_id),
                ),
            })
            .collect()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_history_filter(&self) -> CallHistoryFilter {
        self.call_history.filter
    }

    /// Filter labels in the active **InterfaceLanguage**, in All, Missed, Incoming, Outgoing order.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_history_filter_labels(&self) -> [&'static str; 4] {
        match self.interface_language {
            InterfaceLanguage::German => ["Alle", "Verpasst", "Eingehend", "Ausgehend"],
            InterfaceLanguage::English => ["All", "Missed", "Incoming", "Outgoing"],
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_call_history_filter(&mut self, filter: CallHistoryFilter) {
        self.call_history.filter = filter;
    }

    #[cfg(test)]
    pub fn set_call_clock(&mut self, epoch_secs: i64) {
        self.call_history.clock = Some(epoch_secs);
    }

    pub(crate) fn note_outgoing_call_history(
        &mut self,
        account_id: &AccountId,
        counterpart: &str,
        answered: bool,
    ) {
        self.finish_call_history(account_id);
        self.call_history.open.push(OpenCall {
            account_id: account_id.clone(),
            context: self.context_of_account(account_id),
            direction: CallHistoryDirection::Outgoing,
            counterpart: counterpart.to_owned(),
            started_at_epoch_secs: self.call_history_now(),
            answered,
        });
    }

    pub(crate) fn note_incoming_call_history(&mut self, account_id: &AccountId, counterpart: &str) {
        let already_ringing = self.call_history.open.iter().any(|open| {
            &open.account_id == account_id
                && open.direction == CallHistoryDirection::Incoming
                && !open.answered
        });
        if already_ringing {
            return;
        }
        self.call_history.open.push(OpenCall {
            account_id: account_id.clone(),
            context: self.context_of_account(account_id),
            direction: CallHistoryDirection::Incoming,
            counterpart: counterpart.to_owned(),
            started_at_epoch_secs: self.call_history_now(),
            answered: false,
        });
    }

    pub(crate) fn mark_call_history_answered(&mut self, account_id: &AccountId) {
        if let Some(open) = self
            .call_history
            .open
            .iter_mut()
            .find(|open| &open.account_id == account_id && !open.answered)
        {
            open.answered = true;
        }
    }

    /// Take the running row of `account_id` out, for a **Call** that waits on **Hold**.
    pub(super) fn set_call_history_aside(&mut self, account_id: &AccountId) -> Option<OpenCall> {
        let open = &mut self.call_history.open;
        let index = open.iter().position(|open| {
            &open.account_id == account_id
                && (open.answered || open.direction == CallHistoryDirection::Outgoing)
        })?;
        Some(open.remove(index))
    }

    pub(super) fn reopen_call_history(&mut self, open: OpenCall) {
        self.call_history.open.push(open);
    }

    pub(crate) fn finish_unanswered_incoming(&mut self, account_id: &AccountId) {
        let Some(index) = self.call_history.open.iter().position(|open| {
            &open.account_id == account_id
                && open.direction == CallHistoryDirection::Incoming
                && !open.answered
        }) else {
            return;
        };
        let open = self.call_history.open.remove(index);
        self.store_finished_call(open);
    }

    pub(crate) fn finish_call_history(&mut self, account_id: &AccountId) {
        let Some(index) = self
            .call_history
            .open
            .iter()
            .position(|open| {
                &open.account_id == account_id
                    && (open.answered || open.direction == CallHistoryDirection::Outgoing)
            })
            .or_else(|| {
                self.call_history
                    .open
                    .iter()
                    .position(|open| &open.account_id == account_id)
            })
        else {
            return;
        };
        let open = self.call_history.open.remove(index);
        let duration_secs = self
            .call_history_now()
            .saturating_sub(open.started_at_epoch_secs)
            .max(0) as u64;
        self.store_finished_call_with_duration(open, duration_secs);
    }

    pub(super) fn store_finished_call(&mut self, open: OpenCall) {
        let duration_secs = self
            .call_history_now()
            .saturating_sub(open.started_at_epoch_secs)
            .max(0) as u64;
        self.store_finished_call_with_duration(open, duration_secs);
    }

    fn store_finished_call_with_duration(&mut self, open: OpenCall, duration_secs: u64) {
        let missed = open.direction == CallHistoryDirection::Incoming && !open.answered;
        self.call_history.rows.push(StoredCall {
            account_id: open.account_id,
            context: open.context,
            direction: open.direction,
            missed,
            counterpart: open.counterpart,
            started_at_epoch_secs: open.started_at_epoch_secs,
            duration_secs,
        });
        let account_id = self
            .call_history
            .rows
            .last()
            .map(|row| row.account_id.clone());
        if let Some(account_id) = account_id {
            self.keep_latest_hundred_for(&account_id);
        }
        self.persist_call_history();
    }

    pub(super) fn restore_stored_call_history(
        &mut self,
        records: Vec<xbabel_store::CallHistoryRecord>,
    ) {
        self.call_history.rows = records
            .into_iter()
            .map(|record| StoredCall {
                account_id: record.account_id,
                context: record.context,
                direction: if record.outgoing {
                    CallHistoryDirection::Outgoing
                } else {
                    CallHistoryDirection::Incoming
                },
                missed: record.missed,
                counterpart: record.counterpart,
                started_at_epoch_secs: record.started_at_epoch_secs,
                duration_secs: record.duration_secs,
            })
            .collect();
    }

    fn persist_call_history(&mut self) {
        let records: Vec<xbabel_store::CallHistoryRecord> = self
            .call_history
            .rows
            .iter()
            .map(|row| xbabel_store::CallHistoryRecord {
                account_id: row.account_id.clone(),
                context: row.context,
                outgoing: row.direction == CallHistoryDirection::Outgoing,
                missed: row.missed,
                counterpart: row.counterpart.clone(),
                started_at_epoch_secs: row.started_at_epoch_secs,
                duration_secs: row.duration_secs,
            })
            .collect();
        if let Err(err) = self.store.replace_call_history(&records) {
            self.chat_error = Some(err.to_string());
        }
    }

    fn keep_latest_hundred_for(&mut self, account_id: &AccountId) {
        let count = self
            .call_history
            .rows
            .iter()
            .filter(|row| &row.account_id == account_id)
            .count();
        if count <= 100 {
            return;
        }
        if let Some(oldest) = self
            .call_history
            .rows
            .iter()
            .position(|row| &row.account_id == account_id)
        {
            self.call_history.rows.remove(oldest);
        }
    }

    fn call_history_row_visible(&self, row: &StoredCall) -> bool {
        if !self.context_filter.matches(row.context) {
            return false;
        }
        match self.call_history.filter {
            CallHistoryFilter::All => true,
            CallHistoryFilter::Missed => row.missed,
            CallHistoryFilter::Incoming => row.direction == CallHistoryDirection::Incoming,
            CallHistoryFilter::Outgoing => row.direction == CallHistoryDirection::Outgoing,
        }
    }

    fn call_history_now(&self) -> i64 {
        self.call_history
            .clock
            .unwrap_or_else(|| Utc::now().timestamp())
    }

    fn call_history_direction_label(
        &self,
        direction: CallHistoryDirection,
        missed: bool,
    ) -> String {
        if missed {
            return match self.interface_language {
                InterfaceLanguage::German => "Verpasst",
                InterfaceLanguage::English => "Missed",
            }
            .to_owned();
        }
        match (self.interface_language, direction) {
            (InterfaceLanguage::German, CallHistoryDirection::Incoming) => "Eingehend",
            (InterfaceLanguage::German, CallHistoryDirection::Outgoing) => "Ausgehend",
            (InterfaceLanguage::English, CallHistoryDirection::Incoming) => "Incoming",
            (InterfaceLanguage::English, CallHistoryDirection::Outgoing) => "Outgoing",
        }
        .to_owned()
    }

    fn format_call_history_time(&self, epoch_secs: i64) -> String {
        let zone = self.hub_time_zone();
        let tz: chrono_tz::Tz = zone.parse().unwrap_or(chrono_tz::UTC);
        DateTime::from_timestamp(epoch_secs, 0)
            .map(|instant| {
                instant
                    .with_timezone(&tz)
                    .format("%d.%m.%Y %H:%M")
                    .to_string()
            })
            .unwrap_or_default()
    }
}

fn format_call_duration(duration_secs: u64) -> String {
    let minutes = duration_secs / 60;
    let seconds = duration_secs % 60;
    if minutes >= 60 {
        format!("{}:{:02}:{:02}", minutes / 60, minutes % 60, seconds)
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    /// 2026-10-09 12:00 UTC, which is 14:00 in Europe/Zurich.
    const CALL_START_EPOCH: i64 = 1_791_547_200;

    #[test]
    fn a_past_call_is_still_listed_after_the_hub_opens_again() {
        let dir = tempfile::tempdir().expect("dir");
        let db = dir.path().join("hub.sqlite");
        let mut hub = boot_file_hub(dir.path(), &db);
        hub.place_call("ada").expect("place");
        hub.hangup_call(&AccountId("work".into())).expect("hangup");
        drop(hub);

        let again = boot_file_hub(dir.path(), &db);
        assert_eq!(counterparts(&again), vec!["Ada".to_string()]);
    }

    fn boot_file_hub(dir: &std::path::Path, db: &std::path::Path) -> HubController {
        let store = SqliteHubStore::open(db).expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            time_zone: "Europe/Zurich".into(),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(dir.join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.cached_conversations
            .push(direct_conversation("ada", "Ada"));
        hub.note_live_session(AccountId("work".into()), 9222);
        hub.attach_call_provider(Box::new(ConnectedCall {
            account_id: AccountId("work".into()),
        }));
        hub
    }

    #[test]
    fn a_hub_backup_restores_configuration_and_not_call_history() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            default_jitsi_base_url: "https://meet.example.test/kept".into(),
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            time_zone: "Europe/Zurich".into(),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.cached_conversations
            .push(direct_conversation("ada", "Ada"));
        hub.note_live_session(AccountId("work".into()), 9222);
        hub.attach_call_provider(Box::new(ConnectedCall {
            account_id: AccountId("work".into()),
        }));
        hub.place_call("ada").expect("place");
        hub.hangup_call(&AccountId("work".into())).expect("hangup");
        assert_eq!(counterparts(&hub), vec!["Ada".to_string()]);
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("backup");
        let aside = dir.path().join("koffer.bin");
        hub.save_hub_backup_aside("Koffer", &aside).expect("aside");

        let restored_dir = tempfile::tempdir().expect("restored dir");
        let restored_store = SqliteHubStore::open_in_memory().expect("store");
        let mut restored = HubController::boot_with_secrets(
            HubConfig {
                default_jitsi_base_url: "https://meet.example.test/live".into(),
                ..HubConfig::default()
            },
            Some(restored_dir.path().join("config.toml")),
            Box::new(restored_store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot restored");
        restored
            .begin_hub_backup_import_from_file(&aside, "correct horse")
            .expect("unseal");
        restored.confirm_hub_backup_import().expect("confirm");

        assert_eq!(
            restored.config().default_jitsi_base_url,
            "https://meet.example.test/kept"
        );
        assert!(restored.call_history().is_empty());
    }

    #[test]
    fn placing_a_second_call_while_one_is_up_is_refused() {
        let mut hub = boot_work_hub();
        hub.cached_conversations
            .push(direct_conversation("bob", "Bob"));
        hub.place_call("ada").expect("first call");
        assert!(hub.place_call("bob").is_err());
        assert_eq!(hub.calls_front(), CallsFront::Cockpit);
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("work")
        );
    }

    #[test]
    fn german_call_history_filters_are_alle_verpasst_eingehend_and_ausgehend() {
        let hub = boot_work_hub();
        assert_eq!(
            hub.call_history_filter_labels(),
            ["Alle", "Verpasst", "Eingehend", "Ausgehend"]
        );
    }

    #[test]
    fn english_call_history_filters_are_all_missed_incoming_and_outgoing() {
        let mut hub = boot_work_hub();
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(
            hub.call_history_filter_labels(),
            ["All", "Missed", "Incoming", "Outgoing"]
        );
    }

    #[test]
    fn idle_calls_list_a_past_call_with_direction_icon_time_duration_and_provider_not_account() {
        let mut hub = boot_work_hub();
        hub.set_call_clock(CALL_START_EPOCH);
        hub.place_call("ada").expect("place");
        hub.set_call_clock(CALL_START_EPOCH + 45);
        hub.hangup_call(&AccountId("work".into())).expect("hangup");

        assert_eq!(hub.calls_front(), CallsFront::History);
        assert_eq!(
            hub.call_history(),
            vec![CallHistoryRow {
                direction: CallHistoryDirection::Outgoing,
                direction_icon: crate::surface::LucideIcon::PhoneOutgoing,
                direction_label: "Ausgehend".into(),
                counterpart: "Ada".into(),
                time: "09.10.2026 14:00".into(),
                duration: "0:45".into(),
                provider_micro_icon: crate::surface::provider_micro_icon(&ProviderKind::TeamsOrg),
            }]
        );
    }

    #[test]
    fn a_remote_end_records_one_finished_row() {
        let mut hub = boot_work_hub();
        hub.set_call_clock(CALL_START_EPOCH);
        hub.place_call("ada").expect("place");
        hub.set_call_clock(CALL_START_EPOCH + 45);
        hub.apply_call_event(
            AccountId("work".into()),
            xbabel_core::CallEvent::State(CallState::Ended),
        );

        assert_eq!(
            hub.call_history(),
            vec![CallHistoryRow {
                direction: CallHistoryDirection::Outgoing,
                direction_icon: crate::surface::LucideIcon::PhoneOutgoing,
                direction_label: "Ausgehend".into(),
                counterpart: "Ada".into(),
                time: "09.10.2026 14:00".into(),
                duration: "0:45".into(),
                provider_micro_icon: crate::surface::provider_micro_icon(&ProviderKind::TeamsOrg),
            }]
        );
    }

    #[test]
    fn an_open_call_stays_out_of_history() {
        let mut hub = boot_work_hub();
        hub.place_call("ada").expect("place");

        assert!(hub.call_history().is_empty());
    }

    #[test]
    fn finishing_history_leaves_the_live_call() {
        let mut hub = boot_work_hub();
        hub.place_call("ada").expect("place");

        hub.finish_call_history(&AccountId("work".into()));

        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
    }

    #[test]
    fn missed_filter_lists_only_an_unanswered_incoming_call() {
        let (mut hub, state) = boot_scripted_hub();
        hub.receive_incoming_call_offer(&AccountId("work".into()), offer(1, "Mia"), 10);
        hub.reject_call(&AccountId("work".into())).expect("reject");

        hub.receive_incoming_call_offer(&AccountId("work".into()), offer(2, "Bea"), 10);
        hub.answer_call(&AccountId("work".into())).expect("answer");
        hub.hangup_call(&AccountId("work".into())).expect("hangup");

        *state.borrow_mut() = CallState::Dialing;
        hub.cached_conversations
            .push(direct_conversation("otto", "Otto"));
        hub.place_call("otto").expect("failed outgoing");
        hub.apply_call_event(
            AccountId("work".into()),
            xbabel_core::CallEvent::State(CallState::Ended),
        );

        *state.borrow_mut() = CallState::Connected;
        hub.place_call("ada").expect("outgoing");
        hub.hangup_call(&AccountId("work".into()))
            .expect("hangup outgoing");

        hub.set_call_history_filter(CallHistoryFilter::Missed);
        let names: Vec<_> = hub
            .call_history()
            .into_iter()
            .map(|row| row.counterpart)
            .collect();
        assert_eq!(names, vec!["Mia".to_string()]);
    }

    #[test]
    fn a_missed_call_row_shows_the_missed_icon_and_verpasst() {
        let mut hub = hub_with_mixed_history();
        hub.set_call_history_filter(CallHistoryFilter::Missed);
        let row = hub.call_history().remove(0);
        assert_eq!(
            (row.direction_icon, row.direction_label.as_str()),
            (crate::surface::LucideIcon::PhoneMissed, "Verpasst")
        );
    }

    #[test]
    fn an_english_missed_call_row_says_missed() {
        let mut hub = hub_with_mixed_history();
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        hub.set_call_history_filter(CallHistoryFilter::Missed);
        assert_eq!(hub.call_history()[0].direction_label, "Missed");
    }

    #[test]
    fn an_answered_incoming_call_row_shows_the_incoming_icon() {
        let mut hub = hub_with_mixed_history();
        hub.set_call_history_filter(CallHistoryFilter::Incoming);
        assert_eq!(
            hub.call_history()[0].direction_icon,
            crate::surface::LucideIcon::PhoneIncoming
        );
    }

    #[test]
    fn all_filter_lists_every_row_in_the_active_context() {
        let mut hub = hub_with_mixed_history();
        hub.set_call_history_filter(CallHistoryFilter::All);
        assert_eq!(
            counterparts(&hub),
            vec![
                "Ada".to_string(),
                "Otto".to_string(),
                "Bea".to_string(),
                "Mia".to_string(),
            ]
        );
    }

    #[test]
    fn incoming_filter_lists_incoming_calls() {
        let mut hub = hub_with_mixed_history();
        hub.set_call_history_filter(CallHistoryFilter::Incoming);
        assert_eq!(
            counterparts(&hub),
            vec!["Bea".to_string(), "Mia".to_string()]
        );
    }

    #[test]
    fn outgoing_filter_keeps_a_failed_outgoing_call() {
        let mut hub = hub_with_mixed_history();
        hub.set_call_history_filter(CallHistoryFilter::Outgoing);
        assert_eq!(
            counterparts(&hub),
            vec!["Ada".to_string(), "Otto".to_string()]
        );
    }

    #[test]
    fn another_context_hides_its_rows_until_that_context_is_active() {
        let (mut hub, _work_state, personal_state) = boot_two_context_hub();
        hub.place_call("ada").expect("work call");
        hub.hangup_call(&AccountId("work".into()))
            .expect("hangup work");
        *personal_state.borrow_mut() = CallState::Connected;
        hub.place_call("nia").expect("personal call");
        hub.hangup_call(&AccountId("personal".into()))
            .expect("hangup personal");

        hub.set_context_filter(ContextFilter::Work);
        assert_eq!(counterparts(&hub), vec!["Ada".to_string()]);
        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(counterparts(&hub), vec!["Nia".to_string()]);
        hub.set_context_filter(ContextFilter::Work);
        assert_eq!(counterparts(&hub), vec!["Ada".to_string()]);
    }

    #[test]
    fn the_101st_row_drops_the_oldest_row_for_that_account_only() {
        let (mut hub, _, _) = boot_two_context_hub();
        for n in 0..101 {
            let id = format!("w{n}");
            hub.cached_conversations.push(ConversationSummary {
                id: id.clone(),
                account_id: AccountId("work".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: format!("W{n}"),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            });
            hub.place_call(&id).expect("work call");
            hub.hangup_call(&AccountId("work".into())).expect("hangup");
        }
        for n in 0..100 {
            let id = format!("p{n}");
            hub.cached_conversations.push(ConversationSummary {
                id: id.clone(),
                account_id: AccountId("personal".into()),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: format!("P{n}"),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            });
            hub.place_call(&id).expect("personal call");
            hub.hangup_call(&AccountId("personal".into()))
                .expect("hangup");
        }

        hub.set_context_filter(ContextFilter::Work);
        let work = counterparts(&hub);
        assert_eq!(work.len(), 100);
        assert_eq!(work.first().map(String::as_str), Some("W100"));
        assert!(!work.iter().any(|name| name == "W0"));

        hub.set_context_filter(ContextFilter::Personal);
        let personal = counterparts(&hub);
        assert_eq!(personal.len(), 100);
        assert_eq!(personal.first().map(String::as_str), Some("P99"));
        assert_eq!(personal.last().map(String::as_str), Some("P0"));
    }

    fn counterparts(hub: &HubController) -> Vec<String> {
        hub.call_history()
            .into_iter()
            .map(|row| row.counterpart)
            .collect()
    }

    fn hub_with_mixed_history() -> HubController {
        let (mut hub, state) = boot_scripted_hub();
        hub.receive_incoming_call_offer(&AccountId("work".into()), offer(1, "Mia"), 10);
        hub.reject_call(&AccountId("work".into())).expect("reject");
        hub.receive_incoming_call_offer(&AccountId("work".into()), offer(2, "Bea"), 10);
        hub.answer_call(&AccountId("work".into())).expect("answer");
        hub.hangup_call(&AccountId("work".into())).expect("hangup");
        *state.borrow_mut() = CallState::Dialing;
        hub.cached_conversations
            .push(direct_conversation("otto", "Otto"));
        hub.place_call("otto").expect("failed outgoing");
        hub.apply_call_event(
            AccountId("work".into()),
            xbabel_core::CallEvent::State(CallState::Ended),
        );
        *state.borrow_mut() = CallState::Connected;
        hub.place_call("ada").expect("outgoing");
        hub.hangup_call(&AccountId("work".into()))
            .expect("hangup outgoing");
        hub
    }

    #[test]
    fn a_call_that_is_up_keeps_the_cockpit_in_front() {
        let mut hub = boot_work_hub();
        hub.place_call("ada").expect("place");

        assert_eq!(hub.calls_front(), CallsFront::Cockpit);
    }

    fn offer(ring_id: u64, name: &str) -> xbabel_core::IncomingCallOffer {
        xbabel_core::IncomingCallOffer {
            ring_id,
            caller: xbabel_core::Participant {
                id: name.to_ascii_lowercase(),
                display_name: name.to_owned(),
                email: None,
            },
            conversation_id: None,
            video: false,
            is_group: false,
            subject: None,
        }
    }

    fn direct_conversation(id: &str, title: &str) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }
    }

    fn boot_scripted_hub() -> (HubController, std::rc::Rc<std::cell::RefCell<CallState>>) {
        let state = std::rc::Rc::new(std::cell::RefCell::new(CallState::Connected));
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            time_zone: "Europe/Zurich".into(),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations
            .push(direct_conversation("ada", "Ada"));
        hub.note_live_session(AccountId("work".into()), 9222);
        hub.attach_call_provider(Box::new(ScriptedCall {
            account_id: AccountId("work".into()),
            state: std::rc::Rc::clone(&state),
        }));
        (hub, state)
    }

    struct ScriptedCall {
        account_id: AccountId,
        state: std::rc::Rc<std::cell::RefCell<CallState>>,
    }

    impl CallProvider for ScriptedCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<CallState> {
            Some(*self.state.borrow())
        }
        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn answer(&mut self) -> Result<(), ProviderError> {
            *self.state.borrow_mut() = CallState::Connected;
            Ok(())
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            *self.state.borrow_mut() = CallState::Ended;
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    fn boot_two_context_hub() -> (
        HubController,
        std::rc::Rc<std::cell::RefCell<CallState>>,
        std::rc::Rc<std::cell::RefCell<CallState>>,
    ) {
        let work_state = std::rc::Rc::new(std::cell::RefCell::new(CallState::Connected));
        let personal_state = std::rc::Rc::new(std::cell::RefCell::new(CallState::Connected));
        let store = SqliteHubStore::open_in_memory().expect("store");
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
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Personal,
                },
            ],
            time_zone: "Europe/Zurich".into(),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations
            .push(direct_conversation("ada", "Ada"));
        hub.cached_conversations.push(ConversationSummary {
            id: "nia".into(),
            account_id: AccountId("personal".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Nia".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.note_live_session(AccountId("work".into()), 9222);
        hub.note_live_session(AccountId("personal".into()), 9223);
        hub.attach_call_provider(Box::new(ScriptedCall {
            account_id: AccountId("work".into()),
            state: std::rc::Rc::clone(&work_state),
        }));
        hub.attach_call_provider(Box::new(ScriptedCall {
            account_id: AccountId("personal".into()),
            state: std::rc::Rc::clone(&personal_state),
        }));
        (hub, work_state, personal_state)
    }

    fn boot_work_hub() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            time_zone: "Europe/Zurich".into(),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "ada".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.note_live_session(AccountId("work".into()), 9222);
        hub.attach_call_provider(Box::new(ConnectedCall {
            account_id: AccountId("work".into()),
        }));
        hub
    }

    struct ConnectedCall {
        account_id: AccountId,
    }

    impl CallProvider for ConnectedCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<CallState> {
            Some(CallState::Connected)
        }
        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn answer(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }
}
