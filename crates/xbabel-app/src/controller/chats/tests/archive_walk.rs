//! The Org archive walk runs off the one-second tick (network-off-the-hub-tick 03, ADR-0033).
//! A fake **Provider** counts its network calls and holds its background walk open until the
//! test finishes it, so each test sees what the **Hub** shows on which tick.

use super::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use xbabel_core::{ArchiveWalk, ArchiveWalkReach, ProviderError, SessionHealth};

type Walked = Result<Vec<ConversationSummary>, ProviderError>;

/// What the test sees of the fake: network calls, and the walk it may finish.
#[derive(Clone, Default)]
struct WalkControl {
    load_more_calls: Rc<Cell<usize>>,
    /// The fake's archive cursor: `true` once the walk reached the oldest page.
    walked: Rc<Cell<bool>>,
    walks_started: Rc<RefCell<Vec<ArchiveWalkReach>>>,
    in_flight: Rc<Cell<bool>>,
    /// Pages the running walk has already stored on the cursor, like Org's `older`.
    walked_so_far: Rc<RefCell<Vec<ConversationSummary>>>,
    finished: Rc<RefCell<Option<ArchiveWalk>>>,
    /// `true`: an inbox refresh runs in the background and stays in flight.
    hold_inbox: Rc<Cell<bool>>,
    inbox_in_flight: Rc<Cell<bool>>,
}

impl WalkControl {
    /// The background walk ends with `walked`; the **Hub** has not taken it yet.
    fn finish(&self, walked: Walked) {
        self.finish_walk(match walked {
            Ok(rows) => ArchiveWalk { rows, failed: None },
            Err(err) => ArchiveWalk {
                rows: Vec::new(),
                failed: Some(err),
            },
        });
    }

    /// The running walk stored one more page on the cursor; it is not finished.
    fn walk_page(&self, rows: Vec<ConversationSummary>) {
        self.walked_so_far.borrow_mut().extend(rows);
    }

    fn finish_walk(&self, walk: ArchiveWalk) {
        self.in_flight.set(false);
        *self.finished.borrow_mut() = Some(walk);
    }

    fn started(&self) -> usize {
        self.walks_started.borrow().len()
    }
}

struct HeldArchive {
    account_id: AccountId,
    newest: Vec<ConversationSummary>,
    older: Vec<ConversationSummary>,
    control: WalkControl,
}

impl ChatProvider for HeldArchive {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.newest.clone())
    }

    /// Like Org, the list holds the newest page and every older page walked so far; a fresh
    /// newest page then resets the cursor to the first older page.
    fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.control.walked.set(false);
        let mut listed = self.newest.clone();
        listed.append(&mut self.control.walked_so_far.borrow_mut());
        Ok(listed)
    }

    fn syncs_older_conversation_pages(&self) -> bool {
        true
    }

    fn has_conversation_list(&self) -> bool {
        true
    }

    fn has_older_conversations(&self) -> bool {
        !self.control.walked.get()
    }

    fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.control
            .load_more_calls
            .set(self.control.load_more_calls.get() + 1);
        self.control.walked.set(true);
        Ok(self.older.clone())
    }

    fn begin_background_inbox_refresh(&self) -> bool {
        if self.control.hold_inbox.get() {
            self.control.inbox_in_flight.set(true);
        }
        self.control.hold_inbox.get()
    }

    fn background_inbox_refresh_pending(&self) -> bool {
        self.control.inbox_in_flight.get()
    }

    fn begin_background_archive_walk(&self, reach: ArchiveWalkReach) -> bool {
        self.control.walks_started.borrow_mut().push(reach);
        self.control.in_flight.set(true);
        true
    }

    fn background_archive_walk_pending(&self) -> bool {
        self.control.in_flight.get() || self.control.finished.borrow().is_some()
    }

    /// Like Org, a taken walk moves the cursor past the pages it returned.
    fn take_background_archive_walk(&self) -> Option<ArchiveWalk> {
        let walk = self.control.finished.borrow_mut().take()?;
        if walk.failed.is_none() {
            self.control.walked.set(true);
        }
        Some(walk)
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

fn rows(ids: &[&str]) -> Vec<ConversationSummary> {
    let org = AccountId("teams-org".into());
    ids.iter()
        .map(|id| direct_summary(&org, id, ContextKind::Work, 0))
        .collect()
}

/// The **Conversation** ids the Chats list shows, sorted.
fn listed(hub: &HubController) -> Vec<String> {
    let mut ids: Vec<String> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.id.clone())
        .collect();
    ids.sort();
    ids
}

/// Attach a fresh Org **Provider**, the way a restarted **Session** replaces the old one.
fn attach_held(hub: &mut HubController, newest: &[&str], older: &[&str]) -> WalkControl {
    let control = WalkControl::default();
    hub.attach_chat_provider(Box::new(HeldArchive {
        account_id: AccountId("teams-org".into()),
        newest: rows(newest),
        older: rows(older),
        control: control.clone(),
    }));
    control
}

fn org_hub(newest: &[&str], older: &[&str]) -> (HubController, WalkControl) {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org,
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let control = attach_held(&mut hub, newest, older);
    (hub, control)
}

/// The two list steps of `hub_tick`, in the shell's order.
fn shell_tick(hub: &mut HubController) {
    hub.ask_conversation_list();
    hub.refresh_stream(12);
}

#[test]
fn ticks_never_call_load_more_conversations() {
    let (mut hub, control) = org_hub(&["19:new"], &["19:old"]);
    hub.refresh_live_inbox();

    for _ in 0..5 {
        shell_tick(&mut hub);
    }

    assert_eq!(control.load_more_calls.get(), 0);
}

#[test]
fn older_conversations_appear_together_on_the_tick_that_takes_the_walk() {
    let (mut hub, control) = org_hub(&["19:new"], &["19:old-a", "19:old-b"]);
    hub.refresh_live_inbox();
    shell_tick(&mut hub);
    assert_eq!(listed(&hub), ["19:new"]);

    control.finish(Ok(rows(&["19:old-a", "19:old-b"])));
    assert_eq!(listed(&hub), ["19:new"]);
    shell_tick(&mut hub);

    assert_eq!(listed(&hub), ["19:new", "19:old-a", "19:old-b"]);
}

/// An Org **Hub** whose first walk returned `older` and was taken on a tick.
fn walked_org_hub(newest: &[&str], older: &[&str]) -> (HubController, WalkControl) {
    let (mut hub, control) = org_hub(newest, older);
    hub.refresh_live_inbox();
    shell_tick(&mut hub);
    control.finish(Ok(rows(older)));
    shell_tick(&mut hub);
    (hub, control)
}

#[test]
fn an_inbox_refresh_does_not_start_a_recheck_and_300_ticks_do() {
    let (mut hub, control) = walked_org_hub(&["19:new"], &["19:old"]);
    hub.refresh_live_inbox();

    for _ in 0..299 {
        shell_tick(&mut hub);
    }
    assert_eq!(control.started(), 1);
    shell_tick(&mut hub);

    assert_eq!(control.started(), 2);
}

/// A **Hub** whose recheck walk has started 300 ticks after the first walk was taken.
fn rechecking_org_hub(newest: &[&str], older: &[&str]) -> (HubController, WalkControl) {
    let (mut hub, control) = walked_org_hub(newest, older);
    hub.refresh_live_inbox();
    for _ in 0..300 {
        shell_tick(&mut hub);
    }
    (hub, control)
}

#[test]
fn a_conversation_the_recheck_no_longer_finds_leaves_when_the_recheck_is_taken() {
    let (mut hub, control) = rechecking_org_hub(&["19:new"], &["19:old-a", "19:old-b"]);
    control.finish(Ok(rows(&["19:old-a"])));
    assert_eq!(listed(&hub), ["19:new", "19:old-a", "19:old-b"]);

    shell_tick(&mut hub);

    assert_eq!(listed(&hub), ["19:new", "19:old-a"]);
}

#[test]
fn the_recheck_fills_an_empty_latest_line_and_leaves_words_alone() {
    let (mut hub, control) = rechecking_org_hub(&["19:new"], &["19:old-a", "19:old-b"]);
    for chat in &mut hub.cached_conversations {
        chat.latest_line = match chat.id.as_str() {
            "19:old-a" => String::new(),
            _ => "arrived live".into(),
        };
    }
    let mut walked = rows(&["19:old-a", "19:old-b"]);
    for chat in &mut walked {
        chat.latest_line = "from the walk".into();
        chat.latest_from_self = true;
    }
    control.finish(Ok(walked));
    shell_tick(&mut hub);

    let shown = |id: &str| {
        let rows = hub.chat_list_rows();
        let row = rows.iter().find(|row| row.conversation_id == id);
        row.expect("listed").preview.clone()
    };
    assert_eq!(shown("19:old-a"), "Du: from the walk");
    assert_eq!(shown("19:old-b"), "arrived live");
    let stored = hub.store.list_conversations().expect("stored");
    let stored = stored.iter().find(|chat| chat.id == "19:old-a");
    assert_eq!(stored.expect("stored").latest_line, "from the walk");
}

#[test]
fn a_failed_recheck_page_keeps_every_listed_conversation() {
    let (mut hub, control) = rechecking_org_hub(&["19:new"], &["19:old"]);
    control.finish(Err(ProviderError::new("Archivseite nicht geladen")));

    shell_tick(&mut hub);

    assert_eq!(listed(&hub), ["19:new", "19:old"]);
    assert_eq!(hub.chat_error(), Some("Archivseite nicht geladen"));
}

#[test]
fn load_more_returns_at_once_and_the_next_page_appears_when_taken() {
    let (mut hub, control) = org_hub(&["19:new"], &["19:old"]);
    hub.refresh_live_inbox();
    shell_tick(&mut hub);
    control.finish(Err(ProviderError::new("Archivseite nicht geladen")));
    shell_tick(&mut hub);

    hub.load_more_conversations();
    assert_eq!(control.load_more_calls.get(), 0);
    assert_eq!(listed(&hub), ["19:new"]);
    control.finish(Ok(rows(&["19:old"])));
    shell_tick(&mut hub);

    assert_eq!(listed(&hub), ["19:new", "19:old"]);
}

#[test]
fn a_replaced_provider_walks_its_archive_again() {
    let (mut hub, _replaced) = org_hub(&["19:new"], &["19:old"]);
    hub.refresh_live_inbox();
    shell_tick(&mut hub);

    let fresh = attach_held(&mut hub, &["19:new"], &["19:old"]);
    shell_tick(&mut hub);
    shell_tick(&mut hub);

    assert_eq!(fresh.started(), 1);
}

#[test]
fn a_walk_whose_session_stopped_does_not_finish_the_archive() {
    let (mut hub, _stopped) = org_hub(&["19:new"], &["19:old"]);
    hub.refresh_live_inbox();
    shell_tick(&mut hub);
    hub.stop_teams_account(&AccountId("teams-org".into()));
    shell_tick(&mut hub);
    shell_tick(&mut hub);

    let fresh = attach_held(&mut hub, &["19:new"], &["19:old"]);
    hub.refresh_live_inbox();
    shell_tick(&mut hub);

    assert_eq!(fresh.started(), 1);
}

#[test]
fn a_failed_first_walk_keeps_the_conversations_walked_before_the_failed_page() {
    let (mut hub, control) = org_hub(&["19:new"], &["19:old-a", "19:old-b"]);
    hub.refresh_live_inbox();
    shell_tick(&mut hub);
    control.finish_walk(ArchiveWalk {
        rows: rows(&["19:old-a"]),
        failed: Some(ProviderError::new("Archivseite nicht geladen")),
    });

    shell_tick(&mut hub);

    assert_eq!(listed(&hub), ["19:new", "19:old-a"]);
}

#[test]
fn an_inbox_refresh_during_the_first_walk_lists_no_older_conversation() {
    let (mut hub, control) = org_hub(&["19:new"], &["19:old-a", "19:old-b"]);
    hub.refresh_live_inbox();
    shell_tick(&mut hub);
    control.walk_page(rows(&["19:old-a"]));

    hub.refresh_live_inbox_at(12);

    assert_eq!(listed(&hub), ["19:new"]);
}

#[test]
fn the_recheck_waits_while_a_page_one_refresh_is_in_flight() {
    let (mut hub, control) = walked_org_hub(&["19:new"], &["19:old"]);
    hub.refresh_live_inbox();
    control.hold_inbox.set(true);
    hub.refresh_live_inbox_at(12);

    for _ in 0..300 {
        shell_tick(&mut hub);
    }

    assert_eq!(control.started(), 1);
}

#[test]
fn load_more_starts_no_walk_while_a_page_one_refresh_is_in_flight() {
    let (mut hub, control) = org_hub(&["19:new"], &["19:old"]);
    hub.refresh_live_inbox();
    shell_tick(&mut hub);
    control.finish(Err(ProviderError::new("Archivseite nicht geladen")));
    shell_tick(&mut hub);
    control.hold_inbox.set(true);
    hub.refresh_live_inbox_at(12);

    hub.load_more_conversations();

    assert_eq!(control.started(), 1);
}

#[test]
fn a_finished_walk_whose_cache_write_fails_leaves_an_error_event_and_one_shell_line() {
    use crate::controller::tests::write_refusing_store::WriteRefusingStore;
    use std::sync::atomic::Ordering;
    let (mut hub, control) = org_hub(&["19:new"], &["19:old"]);
    let (store, refuse) = WriteRefusingStore::new();
    hub.store = Box::new(store);
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    hub.refresh_live_inbox();
    shell_tick(&mut hub);
    let capture = xbabel_core::diagnostics::install_capture();
    refuse.store(true, Ordering::SeqCst);

    control.finish(Ok(rows(&["19:old"])));
    shell_tick(&mut hub);

    let lines = capture.lines();
    assert!(
        lines
            .iter()
            .any(|line| line.contains("error") && line.contains("code=upsert_conversation")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|line| line.contains("error")
            && line.contains("code=mark_conversation_archive_walk_finished")),
        "{lines:?}"
    );
    assert!(hub.take_store_failure_notice().is_some());
    assert_eq!(hub.take_store_failure_notice(), None);
}
