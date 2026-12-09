use super::*;

#[test]
fn hub_tick_keeps_a_personal_account_as_one_snapshot() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(paged_chat(
        "teams-personal",
        vec![
            vec![archive_summary(
                "teams-personal",
                ContextKind::Personal,
                "chat-family",
                "Family",
                ConversationKind::Group,
            )],
            vec![archive_summary(
                "teams-personal",
                ContextKind::Personal,
                "chat-holiday",
                "Holiday",
                ConversationKind::Group,
            )],
        ],
    )));
    hub.set_context_filter(ContextFilter::Personal);
    hub.refresh_live_inbox();
    hub.ask_conversation_list();

    assert_eq!(visible_titles(&hub), vec!["Family".to_string()]);
}

#[test]
fn the_conversation_list_shell_asks_the_hub_for_both_archive_lines() {
    let calendar = concat!(
        include_str!("../../ui_calendar/mod.rs"),
        include_str!("../../ui_calendar/chats.rs"),
        include_str!("../../ui_calendar/chat_list_column.rs"),
        include_str!("../../ui_calendar/chat_thread.rs"),
        include_str!("../../ui_calendar/calls.rs"),
        include_str!("../../ui_calendar/today.rs"),
        include_str!("../../ui_calendar/today_slot.rs"),
        include_str!("../../ui_calendar/grids.rs"),
        include_str!("../../ui_calendar/week.rs"),
        include_str!("../../ui_calendar/center.rs"),
    );
    let chats = calendar
        .split("fn render_chat_list_column")
        .nth(1)
        .expect("Chats")
        .split("fn render_chats")
        .next()
        .expect("Chats body");
    assert!(chats.contains("older_chats_label()"));
    assert!(chats.contains("load_more_conversations_label()"));
    assert!(chats.contains("load_more_conversations()"));
}

#[test]
fn hub_one_shot_account_stays_one_snapshot() {
    struct OneShot {
        account_id: AccountId,
    }

    impl ChatProvider for OneShot {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )])
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(OneShot {
        account_id: AccountId("teams-org".into()),
    }));
    hub.refresh_live_inbox();
    hub.ask_conversation_list();
    hub.load_more_conversations();

    assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
    assert_eq!(hub.older_chats_label(), None);
    assert_eq!(hub.load_more_conversations_label(), None);
}

#[test]
fn hub_refresh_keeps_the_newest_org_page_visible_while_older_pages_load() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages: vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-1@unq.gbl.spaces",
                "Archive 1",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-2@unq.gbl.spaces",
                "Archive 2",
                ConversationKind::Direct,
            )],
        ],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: true,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();

    assert_eq!(visible_titles(&hub), vec!["Archive 1".to_string()]);
    assert_eq!(
        hub.older_chats_label(),
        Some("Ältere Chats werden geladen…")
    );
    assert_eq!(hub.load_more_conversations_label(), None);
}

#[test]
fn hub_continue_appends_the_next_older_org_page() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages: vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-1@unq.gbl.spaces",
                "Archive 1",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-2@unq.gbl.spaces",
                "Archive 2",
                ConversationKind::Direct,
            )],
        ],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: true,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    hub.continue_older_conversations();

    assert_eq!(
        visible_titles(&hub),
        vec!["Archive 1".to_string(), "Archive 2".to_string()]
    );
    assert_eq!(hub.older_chats_label(), None);
}

#[test]
fn hub_live_inbox_refresh_returns_before_the_page_fetch_finishes() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::{Duration, Instant};

    struct Gate(Arc<(Mutex<bool>, Condvar)>);
    impl Drop for Gate {
        fn drop(&mut self) {
            let (lock, cv) = &*self.0;
            *lock.lock().expect("gate") = true;
            cv.notify_all();
        }
    }

    struct SlowPage {
        account_id: AccountId,
        gate: Arc<(Mutex<bool>, Condvar)>,
        running: Arc<AtomicBool>,
        ready: Arc<Mutex<Option<Vec<ConversationSummary>>>>,
    }

    impl ChatProvider for SlowPage {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(Vec::new())
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn begin_background_inbox_refresh(&self) -> bool {
            if self.running.swap(true, Ordering::AcqRel) {
                return true;
            }
            let gate = Arc::clone(&self.gate);
            let ready = Arc::clone(&self.ready);
            let running = Arc::clone(&self.running);
            std::thread::spawn(move || {
                let (lock, cv) = &*gate;
                let mut open = lock.lock().expect("gate");
                while !*open {
                    open = cv.wait(open).expect("gate");
                }
                *ready.lock().expect("ready") = Some(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:neu@unq.gbl.spaces",
                    "Neu",
                    ConversationKind::Direct,
                )]);
                running.store(false, Ordering::Release);
            });
            true
        }

        fn background_inbox_refresh_pending(&self) -> bool {
            self.running.load(Ordering::Acquire) || self.ready.lock().expect("ready").is_some()
        }

        fn take_background_inbox_refresh(
            &self,
        ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
            self.ready.lock().expect("ready").take().map(Ok)
        }
    }

    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let _open_on_drop = Gate(Arc::clone(&gate));
    let opened_early = Arc::new(AtomicBool::new(false));
    let watchdog_gate = Arc::clone(&gate);
    let watchdog_flag = Arc::clone(&opened_early);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        let (lock, cv) = &*watchdog_gate;
        let mut open = lock.lock().expect("gate");
        if !*open {
            watchdog_flag.store(true, Ordering::SeqCst);
            *open = true;
            cv.notify_all();
        }
    });
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(SlowPage {
        account_id: AccountId("teams-org".into()),
        gate: Arc::clone(&gate),
        running: Arc::new(AtomicBool::new(false)),
        ready: Arc::new(Mutex::new(None)),
    }));
    let started = Instant::now();
    hub.refresh_live_inbox_at(12);
    assert!(
        started.elapsed() < Duration::from_millis(400),
        "live inbox refresh blocked the caller"
    );
    assert!(
        !opened_early.load(Ordering::SeqCst),
        "live inbox refresh blocked the caller"
    );
    assert!(
        !visible_titles(&hub).iter().any(|title| title == "Neu"),
        "the blocked page must not be visible before it finishes"
    );
    *gate.0.lock().expect("gate") = true;
    gate.1.notify_all();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut applied = false;
    while Instant::now() < deadline {
        if hub.apply_background_inbox_refresh(12) {
            applied = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(applied, "finished page was not applied");
    assert_eq!(visible_titles(&hub), vec!["Neu".to_string()]);
}

#[test]
fn hub_offers_load_more_when_an_older_org_page_fails_past_the_old_cap() {
    struct LateFail {
        account_id: AccountId,
        released: std::sync::atomic::AtomicU32,
        walk: WalkAtOnce,
    }

    impl LateFail {
        fn row(&self, index: u32) -> Result<Vec<ConversationSummary>, ProviderError> {
            if index >= 6 {
                return Err(ProviderError::new("Archivseite nicht geladen"));
            }
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                &format!("19:archive-{index}@unq.gbl.spaces"),
                &format!("Archive {index}"),
                ConversationKind::Direct,
            )])
        }
    }

    impl ChatProvider for LateFail {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.row(1)
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.released.store(1, std::sync::atomic::Ordering::Release);
            self.list_conversations()
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            let next = self.released.load(std::sync::atomic::Ordering::Acquire) + 1;
            let rows = self.row(next)?;
            self.released
                .store(next, std::sync::atomic::Ordering::Release);
            Ok(rows)
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn syncs_older_conversation_pages(&self) -> bool {
            true
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn has_older_conversations(&self) -> bool {
            self.released.load(std::sync::atomic::Ordering::Acquire) < 6
        }

        walks_at_once!();
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(LateFail {
        account_id: AccountId("teams-org".into()),
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    for _ in 0..6 {
        if hub.older_chats_label().is_none() {
            break;
        }
        hub.continue_older_conversations();
    }

    assert_eq!(hub.chat_error(), Some("Archivseite nicht geladen"));
    assert_eq!(hub.older_chats_label(), None);
    assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
}

#[test]
fn hub_sync_lists_org_pages_past_the_old_cap() {
    let pages = (1..=6)
        .map(|page| {
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                &format!("19:archive-{page}@unq.gbl.spaces"),
                &format!("Archive {page}"),
                ConversationKind::Direct,
            )]
        })
        .collect();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages,
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: true,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    for _ in 0..6 {
        if hub.older_chats_label().is_none() {
            break;
        }
        hub.continue_older_conversations();
    }

    assert_eq!(
        visible_titles(&hub),
        (1..=6)
            .map(|page| format!("Archive {page}"))
            .collect::<Vec<_>>()
    );
    assert_eq!(hub.older_chats_label(), None);
    assert_eq!(hub.load_more_conversations_label(), None);
}

#[test]
fn hub_shows_page_one_and_offers_load_more_when_a_visible_account_has_a_next_page() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages: vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )],
        ],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: false,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();

    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace"]
    );
    assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
}

#[test]
fn hub_load_more_appends_the_next_conversation_page() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages: vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )],
        ],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: false,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    hub.load_more_conversations();

    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace", "Grace Hopper"]
    );
}

#[test]
fn hub_load_more_in_context_all_appends_the_next_page_for_every_account() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages: vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )],
        ],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: false,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-personal".into()),
        pages: vec![
            vec![archive_summary(
                "teams-personal",
                ContextKind::Personal,
                "chat-family",
                "Family",
                ConversationKind::Group,
            )],
            vec![archive_summary(
                "teams-personal",
                ContextKind::Personal,
                "chat-holiday",
                "Holiday",
                ConversationKind::Group,
            )],
        ],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: false,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.set_context_filter(ContextFilter::All);
    hub.refresh_live_inbox();
    hub.load_more_conversations();

    assert_eq!(
        visible_titles(&hub),
        vec![
            "Ada Lovelace".to_string(),
            "Family".to_string(),
            "Grace Hopper".to_string(),
            "Holiday".to_string(),
        ]
    );
}

#[test]
fn hub_load_more_in_work_context_appends_only_work_accounts() {
    let mut hub = boot_work_and_personal_archive();
    hub.set_context_filter(ContextFilter::Work);
    hub.refresh_live_inbox();
    hub.load_more_conversations();
    hub.set_context_filter(ContextFilter::All);

    assert_eq!(
        visible_titles(&hub),
        vec![
            "Ada Lovelace".to_string(),
            "Family".to_string(),
            "Grace Hopper".to_string(),
        ]
    );
}

#[test]
fn hub_load_more_in_personal_context_appends_only_personal_accounts() {
    let mut hub = boot_work_and_personal_archive();
    hub.set_context_filter(ContextFilter::Personal);
    hub.refresh_live_inbox();
    hub.load_more_conversations();
    hub.set_context_filter(ContextFilter::All);

    assert_eq!(
        visible_titles(&hub),
        vec![
            "Ada Lovelace".to_string(),
            "Family".to_string(),
            "Holiday".to_string(),
        ]
    );
}

#[test]
fn hub_hides_load_more_after_five_pages_for_that_account() {
    let pages = (1..=6)
        .map(|page| {
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                &format!("19:archive-{page}@unq.gbl.spaces"),
                &format!("Archive {page}"),
                ConversationKind::Direct,
            )]
        })
        .collect();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(paged_chat("teams-org", pages)));
    hub.refresh_live_inbox();
    for _ in 0..4 {
        hub.load_more_conversations();
    }

    assert_eq!(
        visible_titles(&hub),
        (1..=5)
            .map(|page| format!("Archive {page}"))
            .collect::<Vec<_>>()
    );
    assert_eq!(hub.load_more_conversations_label(), None);
    hub.load_more_conversations();
    assert_eq!(
        visible_titles(&hub),
        (1..=5)
            .map(|page| format!("Archive {page}"))
            .collect::<Vec<_>>()
    );
}

#[test]
fn hub_refresh_drops_load_more_depth_and_returns_to_page_one() {
    let pages = (1..=3)
        .map(|page| {
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                &format!("19:archive-{page}@unq.gbl.spaces"),
                &format!("Archive {page}"),
                ConversationKind::Direct,
            )]
        })
        .collect();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(paged_chat("teams-org", pages)));
    hub.refresh_live_inbox();
    hub.load_more_conversations();
    hub.refresh_live_inbox();

    assert_eq!(visible_titles(&hub), vec!["Archive 1".to_string()]);
    assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
    hub.load_more_conversations();
    assert_eq!(
        visible_titles(&hub),
        vec!["Archive 1".to_string(), "Archive 2".to_string()]
    );
}

#[test]
fn hub_refresh_replaces_cached_conversations_with_an_empty_first_page() {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    struct RefreshingChat {
        account_id: AccountId,
        page_one_fetches: AtomicU32,
        offers_older_page: AtomicBool,
    }

    impl ChatProvider for RefreshingChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:stale@unq.gbl.spaces",
                "Stale Cache",
                ConversationKind::Direct,
            )])
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            let fetch = self.page_one_fetches.fetch_add(1, Ordering::SeqCst);
            if fetch == 0 {
                self.offers_older_page.store(true, Ordering::SeqCst);
                return Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )]);
            }
            self.offers_older_page.store(false, Ordering::SeqCst);
            Ok(Vec::new())
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )])
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn has_older_conversations(&self) -> bool {
            self.offers_older_page.load(Ordering::SeqCst)
        }

        fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
            Ok(Vec::new())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(RefreshingChat {
        account_id: AccountId("teams-org".into()),
        page_one_fetches: AtomicU32::new(0),
        offers_older_page: AtomicBool::new(true),
    }));
    hub.refresh_live_inbox();
    hub.load_more_conversations();
    hub.refresh_live_inbox();

    assert_eq!(visible_titles(&hub), Vec::<String>::new());
    assert_eq!(hub.load_more_conversations_label(), None);
}

#[test]
fn hub_hides_load_more_when_a_personal_account_has_no_next_page() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(paged_chat(
        "teams-org",
        vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )],
        ],
    )));
    hub.attach_chat_provider(Box::new(paged_chat(
        "teams-personal",
        vec![vec![archive_summary(
            "teams-personal",
            ContextKind::Personal,
            "chat-family",
            "Family",
            ConversationKind::Group,
        )]],
    )));
    hub.set_context_filter(ContextFilter::Personal);
    hub.refresh_live_inbox();

    assert_eq!(visible_titles(&hub), vec!["Family".to_string()]);
    assert_eq!(hub.load_more_conversations_label(), None);
}

#[test]
fn hub_refresh_shows_profile_batch_error_and_keeps_the_listed_direct() {
    struct ProfileErrorChat {
        account_id: AccountId,
        conversations: Vec<ConversationSummary>,
    }

    impl ChatProvider for ProfileErrorChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }
        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(self.conversations.clone())
        }
        fn conversation_list_error(&self) -> Option<String> {
            Some("HTTP 500: profiles down (chatsvc)".into())
        }
        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }
        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(ProfileErrorChat {
        account_id: AccountId("teams-org".into()),
        conversations: vec![archive_summary(
            "teams-org",
            ContextKind::Work,
            "19:ada@unq.gbl.spaces",
            "Ada Lovelace",
            ConversationKind::Direct,
        )],
    }));
    hub.refresh_live_inbox();

    assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
    assert_eq!(hub.chat_error(), Some("HTTP 500: profiles down (chatsvc)"));
}

#[test]
fn hub_load_more_failure_keeps_listed_conversations_and_shows_the_error() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages: vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )],
        ],
        channels: Vec::new(),
        older_error: Some("Archivseite nicht geladen".into()),
        sync_older_pages: false,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    hub.load_more_conversations();

    assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
    assert_eq!(hub.chat_error(), Some("Archivseite nicht geladen"));
}

#[test]
fn hub_context_filter_hides_foreign_load_more_rows() {
    let mut hub = boot_work_and_personal_archive();
    hub.refresh_live_inbox();
    hub.load_more_conversations();

    hub.set_context_filter(ContextFilter::Work);
    assert_eq!(
        visible_titles(&hub),
        vec!["Ada Lovelace".to_string(), "Grace Hopper".to_string()]
    );
    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(
        visible_titles(&hub),
        vec!["Family".to_string(), "Holiday".to_string()]
    );
}
