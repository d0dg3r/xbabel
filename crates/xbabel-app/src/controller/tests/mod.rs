use super::*;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use xbabel_core::{
    AccountId, CalendarSourceKind, ContextFilter, ContextKind, ProviderKind, UnifiedEvent,
};
use xbabel_store::{AccountConfig, CalendarSourceConfig, HubConfig, HubStore, SqliteHubStore};

fn dual_teams_hub_config() -> HubConfig {
    HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("teams-personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    }
}

struct HeldDirectorySearch {
    inner: Arc<HeldDirectoryInner>,
}

struct HeldDirectoryInner {
    account_id: AccountId,
    latest: Mutex<String>,
    inflight: Mutex<VecDeque<String>>,
    ready: Mutex<Option<(String, Vec<xbabel_core::DirectoryPerson>)>>,
}

impl HeldDirectorySearch {
    fn new(account_id: AccountId) -> Self {
        Self {
            inner: Arc::new(HeldDirectoryInner {
                account_id,
                latest: Mutex::new(String::new()),
                inflight: Mutex::new(VecDeque::new()),
                ready: Mutex::new(None),
            }),
        }
    }

    fn finish_oldest(&self, people: Vec<xbabel_core::DirectoryPerson>) {
        let started = self
            .inner
            .inflight
            .lock()
            .expect("directory search")
            .pop_front()
            .expect("started search");
        let latest = self.inner.latest.lock().expect("directory search").clone();
        if started == latest {
            *self.inner.ready.lock().expect("directory search") = Some((started, people));
        }
    }
}

impl Clone for HeldDirectorySearch {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl ChatProvider for HeldDirectorySearch {
    fn account_id(&self) -> &AccountId {
        &self.inner.account_id
    }
    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<xbabel_core::ConversationSummary>, ProviderError> {
        Ok(Vec::new())
    }
    fn latest_messages(
        &self,
        _conversation_id: &str,
    ) -> Result<Vec<xbabel_core::ChatLine>, ProviderError> {
        Ok(Vec::new())
    }
    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn begin_directory_search(&self, query: &str) -> bool {
        *self.inner.latest.lock().expect("directory search") = query.to_owned();
        self.inner
            .inflight
            .lock()
            .expect("directory search")
            .push_back(query.to_owned());
        true
    }
    fn take_directory_search(
        &self,
    ) -> Option<(
        String,
        Result<Vec<xbabel_core::DirectoryPerson>, ProviderError>,
    )> {
        self.inner
            .ready
            .lock()
            .expect("directory search")
            .take()
            .map(|(query, people)| (query, Ok(people)))
    }
}

struct FakeChat {
    account_id: AccountId,
    health: SessionHealth,
    conversations: Result<Vec<ConversationSummary>, String>,
    messages: Result<Vec<ChatLine>, String>,
    send_error: Option<String>,
}

impl ChatProvider for FakeChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn session_health(&self) -> SessionHealth {
        self.health
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.conversations.clone().map_err(ProviderError::new)
    }
    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.messages.clone().map_err(ProviderError::new)
    }
    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        match &self.send_error {
            Some(err) => Err(ProviderError::new(err.clone())),
            None => Ok(()),
        }
    }
    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

struct FakePresence {
    account_id: AccountId,
    status: PresenceStatus,
}

impl PresenceProvider for FakePresence {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn current_presence(&self) -> Result<PresenceStatus, ProviderError> {
        Ok(self.status)
    }
}

struct FakeCall {
    account_id: AccountId,
    state: Option<CallState>,
}

impl CallProvider for FakeCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        self.state
    }
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        self.state = Some(CallState::Connected);
        Ok(())
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Connected);
        Ok(())
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        Ok(())
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn chat_summary(
    id: &str,
    account: &str,
    context: ContextKind,
    kind: ConversationKind,
    title: &str,
    unread: u32,
    line: &str,
) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        context,
        kind,
        title: title.into(),
        unread_count: unread,
        latest_line: line.into(),
        latest_from_self: false,
        presence: Some(PresenceStatus::Away),
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

struct AnswerFailsCall {
    account_id: AccountId,
}

impl CallProvider for AnswerFailsCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        None
    }
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new("ring gone"))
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

struct LockStage {
    lock: std::sync::Arc<std::sync::Mutex<xbabel_core::ChromiumProfileLock>>,
    held: Vec<String>,
    opens: Vec<String>,
}

impl MeetingStageController for LockStage {
    fn open_stage(
        &mut self,
        account_id: &AccountId,
        link: &MeetingLink,
    ) -> Result<(), ProviderError> {
        self.lock
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .try_acquire(&account_id.0)?;
        self.held.push(account_id.0.clone());
        self.opens.push(link.url.clone());
        Ok(())
    }
    fn toggle_mute(&mut self) -> Result<String, ProviderError> {
        Ok("stumm".into())
    }
    fn close_stage(&mut self) -> Result<(), ProviderError> {
        let mut guard = self.lock.lock().unwrap_or_else(|err| err.into_inner());
        for id in self.held.drain(..) {
            guard.release(&id);
        }
        Ok(())
    }
}

fn two_teams_config() -> HubConfig {
    HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("teams:personal:2".into()),
                display_name: "Personal".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    }
}

struct RecordingCall {
    account_id: AccountId,
    placed: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    state: std::rc::Rc<std::cell::RefCell<Option<CallState>>>,
}

impl CallProvider for RecordingCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        *self.state.borrow()
    }
    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.placed.borrow_mut().push(conversation_id.to_string());
        *self.state.borrow_mut() = Some(CallState::Dialing);
        Ok(())
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        *self.state.borrow_mut() = Some(CallState::Connected);
        Ok(())
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        *self.state.borrow_mut() = Some(CallState::Ended);
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        *self.state.borrow_mut() = Some(CallState::Ended);
        Ok(())
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

struct ReuseStage {
    lock: std::sync::Arc<std::sync::Mutex<xbabel_core::ChromiumProfileLock>>,
    partition: String,
    reused: std::rc::Rc<std::cell::RefCell<Vec<(u16, String)>>>,
    returned: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    spawned: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
}

impl MeetingStageController for ReuseStage {
    fn open_stage(
        &mut self,
        account_id: &AccountId,
        link: &MeetingLink,
    ) -> Result<(), ProviderError> {
        self.lock
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .try_acquire(&self.partition)
            .map_err(|_| {
                ProviderError::new(format!(
                    "Chromium-Profil '{}' ist bereits geöffnet",
                    self.partition
                ))
            })?;
        self.spawned
            .borrow_mut()
            .push(format!("{} {}", account_id.0, link.url));
        Ok(())
    }

    fn show_borrowed_session(
        &mut self,
        _account_id: &AccountId,
        _context: ContextKind,
        link: &MeetingLink,
        devtools: u16,
    ) -> Result<(), ProviderError> {
        self.reused.borrow_mut().push((devtools, link.url.clone()));
        Ok(())
    }

    fn return_borrowed_session(&mut self, return_url: &str) -> Result<(), ProviderError> {
        self.returned.borrow_mut().push(return_url.to_string());
        Ok(())
    }

    fn toggle_mute(&mut self) -> Result<String, ProviderError> {
        Ok("stumm".into())
    }

    fn close_stage(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
}

struct FakeStage {
    opened: std::rc::Rc<std::cell::RefCell<Vec<(AccountId, ContextKind, String)>>>,
    muted: std::rc::Rc<std::cell::RefCell<bool>>,
    closed: std::rc::Rc<std::cell::RefCell<usize>>,
}

impl xbabel_stage::MeetingStageController for FakeStage {
    fn open_stage(
        &mut self,
        account_id: &AccountId,
        link: &MeetingLink,
    ) -> Result<(), xbabel_core::ProviderError> {
        self.open_stage_in_context(account_id, ContextKind::Personal, link, None)
    }

    fn open_stage_in_context(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
        link: &MeetingLink,
        _talk_base_url: Option<&str>,
    ) -> Result<(), xbabel_core::ProviderError> {
        self.opened
            .borrow_mut()
            .push((account_id.clone(), context, link.url.clone()));
        Ok(())
    }

    fn toggle_mute(&mut self) -> Result<String, xbabel_core::ProviderError> {
        let mut muted = self.muted.borrow_mut();
        *muted = !*muted;
        Ok(if *muted {
            "muted".to_string()
        } else {
            "unmuted".to_string()
        })
    }

    fn close_stage(&mut self) -> Result<(), xbabel_core::ProviderError> {
        *self.closed.borrow_mut() += 1;
        Ok(())
    }
}

struct ErrStage;

impl xbabel_stage::MeetingStageController for ErrStage {
    fn open_stage(
        &mut self,
        _account_id: &AccountId,
        _link: &MeetingLink,
    ) -> Result<(), xbabel_core::ProviderError> {
        Err(xbabel_core::ProviderError::new("Stage spawn failed"))
    }

    fn toggle_mute(&mut self) -> Result<String, xbabel_core::ProviderError> {
        Err(xbabel_core::ProviderError::new("no stage"))
    }

    fn close_stage(&mut self) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }
}

fn boot_matrix_hub() -> (HubController, AccountId) {
    use xbabel_store::InMemorySecretStore;
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let matrix_id = hub
        .add_matrix_account(
            "Matrix",
            "https://matrix.example.test",
            "@joe:example.test",
            "DEV1",
            "token",
            ContextKind::Personal,
        )
        .expect("matrix");
    let account_id = hub
        .config()
        .matrix_accounts
        .iter()
        .find(|a| a.id == matrix_id)
        .unwrap()
        .account_id
        .clone();
    (hub, account_id)
}

fn boot_talk_hub(context: ContextKind) -> (HubController, AccountId) {
    use xbabel_store::InMemorySecretStore;
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let talk_id = hub
        .add_talk_account(
            "Talk",
            "https://cloud.example.lan",
            "joe",
            "app-password-token",
            context,
        )
        .expect("talk");
    let account_id = hub
        .config()
        .talk_accounts
        .iter()
        .find(|a| a.id == talk_id)
        .unwrap()
        .account_id
        .clone();
    (hub, account_id)
}

fn boot_slack_hub(context: ContextKind) -> (HubController, AccountId) {
    use xbabel_store::InMemorySecretStore;
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let slack_id = hub
        .add_slack_account(
            "Slack",
            "T01234567",
            "example-team",
            "U0ABCDEF",
            "xoxp-token",
            context,
        )
        .expect("slack");
    let account_id = hub
        .config()
        .slack_accounts
        .iter()
        .find(|a| a.id == slack_id)
        .unwrap()
        .account_id
        .clone();
    (hub, account_id)
}

fn boot_sip_hub() -> (HubController, String, AccountId) {
    use xbabel_core::SipTransport;
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let endpoint_id = hub
        .add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
    let account_id = hub.config().sip_endpoints[0].account_id.clone();
    (hub, endpoint_id, account_id)
}

/// A fake **Provider**'s background archive walk that finishes inside `begin`, so the tick that
/// starts it also takes it. It walks with the fake's own `load_more_conversations`.
#[derive(Default)]
pub(in crate::controller) struct WalkAtOnce(std::cell::RefCell<Option<xbabel_core::ArchiveWalk>>);

impl WalkAtOnce {
    pub(in crate::controller) fn begin(
        &self,
        provider: &dyn ChatProvider,
        reach: xbabel_core::ArchiveWalkReach,
    ) -> bool {
        let mut walk = xbabel_core::ArchiveWalk::default();
        loop {
            let page = match provider.load_more_conversations() {
                Ok(page) => page,
                Err(err) => {
                    walk.failed = Some(err);
                    break;
                }
            };
            let last = page.is_empty()
                || reach == xbabel_core::ArchiveWalkReach::NextPage
                || !provider.has_older_conversations();
            walk.rows.extend(page);
            if last {
                break;
            }
        }
        *self.0.borrow_mut() = Some(walk);
        true
    }

    pub(in crate::controller) fn pending(&self) -> bool {
        self.0.borrow().is_some()
    }

    pub(in crate::controller) fn take(&self) -> Option<xbabel_core::ArchiveWalk> {
        self.0.borrow_mut().take()
    }
}

/// The three background archive walk methods of a fake with a `walk: WalkAtOnce` field.
macro_rules! walks_at_once {
    () => {
        fn begin_background_archive_walk(&self, reach: xbabel_core::ArchiveWalkReach) -> bool {
            self.walk.begin(self, reach)
        }

        fn background_archive_walk_pending(&self) -> bool {
            self.walk.pending()
        }

        fn take_background_archive_walk(&self) -> Option<xbabel_core::ArchiveWalk> {
            self.walk.take()
        }
    };
}
pub(in crate::controller) use walks_at_once;

struct PagedChat {
    account_id: AccountId,
    pages: Vec<Vec<ConversationSummary>>,
    channels: Vec<ChannelSummary>,
    older_error: Option<String>,
    sync_older_pages: bool,
    released: std::sync::atomic::AtomicU32,
    walk: WalkAtOnce,
}

impl ChatProvider for PagedChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.pages.first().cloned().unwrap_or_default())
    }

    fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.released.store(1, std::sync::atomic::Ordering::Release);
        self.list_conversations()
    }

    fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let next = self.released.load(std::sync::atomic::Ordering::Acquire) + 1;
        if !self.sync_older_pages && next > CONVERSATION_ARCHIVE_PAGE_CAP {
            return Ok(Vec::new());
        }
        if next > 1
            && let Some(message) = &self.older_error
        {
            return Err(ProviderError::new(message.clone()));
        }
        let index = usize::try_from(next).unwrap_or(0);
        let Some(rows) = self.pages.get(index.wrapping_sub(1)) else {
            return Ok(Vec::new());
        };
        self.released
            .store(next, std::sync::atomic::Ordering::Release);
        Ok(rows.clone())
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
        Ok(self.channels.clone())
    }

    fn syncs_older_conversation_pages(&self) -> bool {
        self.sync_older_pages
    }

    fn has_conversation_list(&self) -> bool {
        !self.pages.is_empty()
    }

    fn has_older_conversations(&self) -> bool {
        let released = self.released.load(std::sync::atomic::Ordering::Acquire);
        let next = released.saturating_add(1);
        if !self.sync_older_pages && next > CONVERSATION_ARCHIVE_PAGE_CAP {
            return false;
        }
        usize::try_from(next).is_ok_and(|index| index >= 1 && index <= self.pages.len())
    }

    /// Only a provider that syncs its older pages walks them in the background.
    fn begin_background_archive_walk(&self, reach: xbabel_core::ArchiveWalkReach) -> bool {
        self.sync_older_pages && self.walk.begin(self, reach)
    }

    fn background_archive_walk_pending(&self) -> bool {
        self.walk.pending()
    }

    fn take_background_archive_walk(&self) -> Option<xbabel_core::ArchiveWalk> {
        self.walk.take()
    }
}

fn archive_summary(
    account: &str,
    context: ContextKind,
    id: &str,
    title: &str,
    kind: ConversationKind,
) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        context,
        kind,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

fn visible_titles(hub: &HubController) -> Vec<String> {
    hub.visible_conversations()
        .iter()
        .map(|chat| chat.title.clone())
        .collect()
}

fn paged_chat(account: &str, pages: Vec<Vec<ConversationSummary>>) -> PagedChat {
    PagedChat {
        account_id: AccountId(account.into()),
        pages,
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: false,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }
}

fn boot_work_and_personal_archive() -> HubController {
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
    hub
}

mod avatars;
mod avatars_participant;
mod avatars_personal;
mod avatars_personal_in_org;
mod avatars_personal_surfaces;
mod boot;
mod calendar;
mod calendar_connect_form;
mod calendar_month_shell;
mod calendar_shell;
mod calendar_sync_batch;
mod calendar_sync_removals;
mod calls;
mod calls_2;
mod channel_meeting_message_id;
mod chats;
mod chats_2;
mod conversation_shell;
mod event_answer;
mod external_links;
mod google_api_disabled;
mod google_invitation_answer;
mod hub;
mod hub_2;
mod hub_3;
mod hub_4;
mod hub_sync;
pub(crate) mod instant_pair;
mod invitation_answer;
mod invitation_reply;
mod invitation_settings;
mod invitation_shell;
mod invitation_updates;
mod invitations;
mod jitsi_always_stage;
mod jitsi_call;
mod jitsi_fallback;
mod jitsi_join_wait;
mod jitsi_meeting_chat;
pub(super) mod jitsi_participants;
mod jitsi_pasted_link;
mod jitsi_reactions;
mod mail_contacts_call_connect_form;
mod matrix;
mod matrix_connect_form;
mod matrix_talk_lines;
mod message_author;
mod open_row_account;
mod outlook_token_renewal;
mod palette;
mod palette_channels;
mod palette_conversation_rules;
mod palette_conversations;
mod palette_people;
mod palette_shell;
mod people;
mod personal_media;
mod plugin;
mod reminder_after_sync;
mod row_state_account;
mod screen_state_shell;
mod settings;
mod settings_connect_errors;
mod settings_connect_search;
mod settings_shell;
mod slack;
mod slack_actions;
mod slack_boot;
mod slack_connect_form;
mod slack_duplicate;
mod slack_membership;
mod slack_minute;
mod slack_open;
mod slack_readable;
mod slack_reauth;
mod slack_sentences;
mod slack_ticks;
mod slack_unread;
mod slack_wrapped;
mod spoken;
mod spoken_bars;
mod stage;
mod status_error;
mod status_error_shell;
mod stream_days;
mod stream_links;
mod stream_message_links;
mod stream_parts;
mod stream_pictures;
mod stream_policy_marks;
mod stream_scroll;
mod stream_time;
mod talk;
mod talk_teams_plugin_connect_form;
mod teams_graph_tokens;
mod teams_session_health;
mod teams_session_page;
mod teams_session_start;
mod today;
mod today_loop_nav;
mod today_loop_shell;
mod voice_message;
pub(crate) mod write_refusing_store;
