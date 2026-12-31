use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_core::{
    AccountId, ChannelSummary, ChatLine, ChatProvider, ContextKind, ConversationKind,
    ConversationSummary, ProviderKind,
};
use xbabel_core::{CallCommand, CallStartMedia, CallState, CallTarget};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

struct RecordingChat {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    channels: Vec<ChannelSummary>,
    sent: Rc<RefCell<Vec<(String, String)>>>,
}

impl ChatProvider for RecordingChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
        Ok(self.conversations.clone())
    }

    fn has_conversation_list(&self) -> bool {
        true
    }

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, xbabel_core::ProviderError> {
        Ok(self.channels.clone())
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(
        &mut self,
        conversation_id: &str,
        text: &str,
    ) -> Result<(), xbabel_core::ProviderError> {
        self.sent
            .borrow_mut()
            .push((conversation_id.to_string(), text.to_string()));
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }
}

fn quiet_incoming_on_a_borrowed_session() -> (HubController, AccountId) {
    let account_id = AccountId("work".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_call_provider(Box::new(HangupOnlyCall {
        account_id: account_id.clone(),
    }));
    hub.mark_session_borrowed(&account_id);
    hub.receive_incoming_call(&account_id, 12);
    assert!(
        hub.incoming_call_on_meeting_stage(),
        "a borrowed Session keeps the incoming Call on the MeetingStage"
    );
    (hub, account_id)
}

struct HangupOnlyCall {
    account_id: AccountId,
}

impl CallProvider for HangupOnlyCall {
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

fn hub_with_org_call_and_chats() -> (HubController, AccountId) {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![
                ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: org.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                },
                ConversationSummary {
                    id: "19:bob_me@unq.gbl.spaces".into(),
                    account_id: org.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Bob".into(),
                    unread_count: 0,
                    latest_line: "hey".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                },
            ],
        )
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "hi")],
            1000,
        ),
    );
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.refresh_live_inbox();
    (hub, org)
}

fn hub_with_org_and_personal_directory() -> (HubController, AccountId, AccountId) {
    use xbabel_core::DirectoryPerson;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;
    use xbabel_teams::personal_chat::{TeamsPersonalLibraryCall, TeamsPersonalLibraryChat};

    let org = AccountId("teams-org".into());
    let personal = AccountId("teams-personal".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: personal.clone(),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.note_live_session(org.clone(), 9222);
    hub.note_live_session(personal.clone(), 9223);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-org".into(),
                account_id: org.clone(),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@contoso.example".into()),
            }]),
    );
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(personal.clone(), Vec::new())
            .with_my_user_id("me-personal")
            .with_directory_hits(vec![DirectoryPerson {
                id: "mia-personal".into(),
                account_id: personal.clone(),
                display_name: "Mia Keller".into(),
                email: Some("mia@example.test".into()),
            }]),
    );
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::new(personal.clone()));
    (hub, org, personal)
}

struct RecordingDial {
    account_id: AccountId,
    log: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    state: Option<CallState>,
}

impl CallProvider for RecordingDial {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        self.state
    }

    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        self.log.borrow_mut().push("place-without-callee".into());
        self.state = Some(CallState::Dialing);
        Ok(())
    }

    fn place_call_with_media(
        &mut self,
        conversation_id: &str,
        media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        let _ = media;
        self.place_call(conversation_id)
    }

    fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
        if let CallCommand::Dial {
            target: CallTarget::People { callees, .. },
            ..
        } = command
        {
            self.log
                .borrow_mut()
                .extend(callees.into_iter().map(|callee| callee.id));
            self.state = Some(CallState::Dialing);
            return Ok(());
        }
        Err(ProviderError::unsupported("dispatch_call_command"))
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

#[derive(Clone)]
struct LiveOrgDirectoryFakeTransport {
    answers: std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<serde_json::Value>>>,
    urls: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl xbabel_teams::teams_engine::chatsvc::messages::MessageTransport
    for LiveOrgDirectoryFakeTransport
{
    async fn send(
        &self,
        request: xbabel_teams::teams_engine::session::Request,
    ) -> xbabel_teams::teams_engine::chatsvc::Result<xbabel_teams::teams_engine::session::ApiResponse>
    {
        self.urls.lock().unwrap().push(request.url);
        let body = self
            .answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(serde_json::Value::Null);
        Ok(xbabel_teams::teams_engine::session::ApiResponse {
            status: 200,
            body,
            retry_after: None,
        })
    }
}

impl xbabel_teams::teams_engine::chatsvc::pins::CsaTransport for LiveOrgDirectoryFakeTransport {
    async fn send(
        &self,
        request: xbabel_teams::teams_engine::session::Request,
    ) -> xbabel_teams::teams_engine::chatsvc::Result<xbabel_teams::teams_engine::session::ApiResponse>
    {
        xbabel_teams::teams_engine::chatsvc::messages::MessageTransport::send(self, request).await
    }
}

#[derive(Clone)]
struct OrgPageScript(std::sync::Arc<OrgPageAnswers>);

struct OrgPageAnswers {
    answers: std::sync::Mutex<std::collections::VecDeque<(u16, serde_json::Value)>>,
}

impl xbabel_teams::teams_engine::chatsvc::messages::MessageTransport for OrgPageScript {
    async fn send(
        &self,
        _request: xbabel_teams::teams_engine::session::Request,
    ) -> xbabel_teams::teams_engine::chatsvc::Result<xbabel_teams::teams_engine::session::ApiResponse>
    {
        let (status, body) = self
            .0
            .answers
            .lock()
            .expect("answers")
            .pop_front()
            .unwrap_or((500, serde_json::json!({"error": "no scripted answer"})));
        Ok(xbabel_teams::teams_engine::session::ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

struct ListedConversations {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    image: Option<String>,
    latest_at: Option<i64>,
}

impl ChatProvider for ListedConversations {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
        Ok(self.conversations.clone())
    }

    fn latest_messages(
        &self,
        _conversation_id: &str,
    ) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(
        &mut self,
        _conversation_id: &str,
        _text: &str,
    ) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        if self
            .conversations
            .iter()
            .any(|chat| chat.id == conversation_id)
        {
            self.latest_at
        } else {
            None
        }
    }

    fn supplied_conversation_image(&self, conversation_id: &str) -> Option<String> {
        if self
            .conversations
            .iter()
            .any(|chat| chat.id == conversation_id)
        {
            self.image.clone()
        } else {
            None
        }
    }
}

fn publishing_pair(
    work_status: xbabel_core::PresenceStatus,
    personal_status: xbabel_core::PresenceStatus,
) -> (
    HubController,
    Rc<RefCell<RecordingPresenceState>>,
    Rc<RefCell<RecordingPresenceState>>,
) {
    use xbabel_core::SessionHealth;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let work = AccountId("work".into());
    let personal = AccountId("personal".into());
    for (id, name) in [(work.clone(), "Arbeit"), (personal.clone(), "Privat")] {
        hub.config.accounts.push(AccountConfig {
            id,
            display_name: name.into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
    }
    let (work_presence, work_state) = RecordingPresence::sharing(work.clone(), work_status, true);
    let (personal_presence, personal_state) =
        RecordingPresence::sharing(personal.clone(), personal_status, true);
    hub.attach_presence_provider(Box::new(work_presence));
    hub.attach_presence_provider(Box::new(personal_presence));
    hub.observe_session_health(&work, SessionHealth::Connected);
    hub.observe_session_health(&personal, SessionHealth::Connected);
    (hub, work_state, personal_state)
}

fn assert_stored_configuration_has_no_presence(hub: &HubController) {
    let config = serde_json::to_value(hub.config()).expect("config");
    assert!(!json_has_presence_field(&config), "{config}");
    let payload = hub.hub_backup_payload().expect("backup");
    let backup: serde_json::Value = serde_json::from_slice(&payload).expect("backup json");
    assert!(!json_has_presence_field(&backup), "{backup}");
}

fn json_has_presence_field(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            map.keys()
                .any(|key| key.to_ascii_lowercase().contains("presence"))
                || map.values().any(json_has_presence_field)
        }
        serde_json::Value::Array(items) => items.iter().any(json_has_presence_field),
        _ => false,
    }
}

struct StubCall {
    account_id: AccountId,
}

impl CallProvider for StubCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<xbabel_core::CallState> {
        None
    }

    fn place_call(&mut self, _conversation_id: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn answer(&mut self) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn reject(&mut self) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn set_muted(&mut self, _muted: bool) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }
}

fn hub_with_publishing_presence(
    status: xbabel_core::PresenceStatus,
) -> (HubController, Rc<RefCell<RecordingPresenceState>>) {
    use xbabel_core::SessionHealth;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let work = AccountId("work".into());
    hub.config.accounts.push(AccountConfig {
        id: work.clone(),
        display_name: "Arbeit".into(),
        provider: ProviderKind::TeamsOrg,
        context: ContextKind::Work,
    });
    let (presence, state) = RecordingPresence::sharing(work.clone(), status, true);
    hub.attach_presence_provider(Box::new(presence));
    hub.observe_session_health(&work, SessionHealth::Connected);
    (hub, state)
}

fn locked_in_call_rows(
    in_call: &str,
    available: &str,
    busy: &str,
    away: &str,
    offline: &str,
) -> Vec<(xbabel_core::PresenceStatus, String, bool, bool)> {
    use xbabel_core::PresenceStatus;
    vec![
        (PresenceStatus::InCall, in_call.into(), true, true),
        (PresenceStatus::Available, available.into(), false, true),
        (PresenceStatus::Busy, busy.into(), false, true),
        (PresenceStatus::Away, away.into(), false, true),
        (PresenceStatus::Offline, offline.into(), false, true),
    ]
}

fn presence_choice_rows(
    menu: &[xbabel_core::TrayMenuRow],
) -> Vec<(xbabel_core::PresenceStatus, String, bool, bool)> {
    menu.iter()
        .find_map(|row| match row {
            xbabel_core::TrayMenuRow::Presence { choices, .. } => Some(
                choices
                    .iter()
                    .map(|choice| {
                        (
                            choice.status,
                            choice.label.clone(),
                            choice.marked,
                            choice.locked,
                        )
                    })
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default()
}

struct RecordingPresenceState {
    status: PresenceStatus,
    accepts: bool,
    reject: bool,
}

struct RecordingPresence {
    account_id: AccountId,
    state: Rc<RefCell<RecordingPresenceState>>,
    answer: Option<(u64, Result<(), xbabel_core::ProviderError>)>,
}

impl RecordingPresence {
    fn new(account_id: AccountId, status: PresenceStatus, accepts: bool) -> Self {
        Self::sharing(account_id, status, accepts).0
    }

    fn sharing(
        account_id: AccountId,
        status: PresenceStatus,
        accepts: bool,
    ) -> (Self, Rc<RefCell<RecordingPresenceState>>) {
        let state = Rc::new(RefCell::new(RecordingPresenceState {
            status,
            accepts,
            reject: false,
        }));
        (
            Self {
                account_id,
                state: Rc::clone(&state),
                answer: None,
            },
            state,
        )
    }
}

impl PresenceProvider for RecordingPresence {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn current_presence(&self) -> Result<PresenceStatus, xbabel_core::ProviderError> {
        Ok(self.state.borrow().status)
    }

    fn accepts_presence_choice(&self) -> bool {
        self.state.borrow().accepts
    }

    /// Answers at once: the choice holds no network.
    fn begin_presence_choice(&mut self, choice: PresenceStatus, sequence: u64) {
        let mut state = self.state.borrow_mut();
        let answer = if state.reject || !state.accepts {
            Err(xbabel_core::ProviderError::new("rejected"))
        } else {
            state.status = choice;
            Ok(())
        };
        self.answer = Some((sequence, answer));
    }

    fn take_presence_choice(&mut self) -> Option<(u64, Result<(), xbabel_core::ProviderError>)> {
        self.answer.take()
    }
}

fn presence_marks(menu: &[xbabel_core::TrayMenuRow]) -> Vec<(xbabel_core::PresenceStatus, bool)> {
    menu.iter()
        .find_map(|row| match row {
            xbabel_core::TrayMenuRow::Presence { choices, .. } => Some(
                choices
                    .iter()
                    .map(|choice| (choice.status, choice.marked))
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default()
}

fn tray_presence(
    menu: &[xbabel_core::TrayMenuRow],
) -> Option<(String, Vec<(xbabel_core::PresenceStatus, String)>)> {
    menu.iter().find_map(|row| match row {
        xbabel_core::TrayMenuRow::Presence { title, choices } => Some((
            title.clone(),
            choices
                .iter()
                .map(|choice| (choice.status, choice.label.clone()))
                .collect(),
        )),
        _ => None,
    })
}

fn presence_menu_has_no_quiet_hours(hub: &HubController) -> bool {
    let menu = hub.tray_snapshot().menu;
    let labels = menu_labels(&menu);
    labels.iter().all(|label| {
        !label.contains("Ruhezeiten") && !label.contains("Quiet hours") && label != "QuietHours"
    }) && tray_presence(&menu).is_some_and(|(_, choices)| {
        choices
            .iter()
            .all(|(_, label)| !label.contains("Ruhezeiten") && !label.contains("Quiet hours"))
    })
}

fn menu_labels(menu: &[xbabel_core::TrayMenuRow]) -> Vec<String> {
    menu.iter()
        .filter_map(|row| match row {
            xbabel_core::TrayMenuRow::Event { label, .. }
            | xbabel_core::TrayMenuRow::Answer { label }
            | xbabel_core::TrayMenuRow::Reject { label }
            | xbabel_core::TrayMenuRow::Mute { label }
            | xbabel_core::TrayMenuRow::Hangup { label }
            | xbabel_core::TrayMenuRow::Settings { label }
            | xbabel_core::TrayMenuRow::Quit { label } => Some(label.clone()),
            xbabel_core::TrayMenuRow::Presence { title, .. } => Some(title.clone()),
            xbabel_core::TrayMenuRow::PresenceChoice { .. } => None,
            xbabel_core::TrayMenuRow::Separator => None,
        })
        .collect()
}

fn sip_hub() -> (HubController, AccountId) {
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
    hub.add_sip_account(
        "Home",
        "sip:pbx.example.test",
        "1001",
        "pw",
        ContextKind::Work,
        SipTransport::Udp,
    )
    .expect("sip");
    let account_id = hub.config().sip_endpoints[0].account_id.clone();
    (hub, account_id)
}

fn direct_summary(
    account_id: &AccountId,
    id: &str,
    context: ContextKind,
    unread_count: u32,
) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: account_id.clone(),
        context,
        kind: ConversationKind::Direct,
        title: id.into(),
        unread_count,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

fn channel_summary(account_id: &AccountId, id: &str, unread_count: u32) -> ChannelSummary {
    ChannelSummary {
        id: id.into(),
        account_id: account_id.clone(),
        title: id.into(),
        unread_count,
        latest_line: String::new(),
        team_id: None,
        image: None,
    }
}

mod archive_walk;
mod blocking_fake;
mod blocking_provider_reads;
mod blocking_provider_sends;
mod blocking_provider_wake;
mod blocking_provider_worker;
mod call_chat_history;
mod call_media;
mod call_media_2;
mod chat_list;
mod chat_list_2;
mod chat_list_cache;
mod chat_list_header;
mod chat_list_provider_reads;
mod chat_list_window;
mod chat_providers;
mod chat_request;
mod conversation_actions;
mod conversation_lists;
mod conversation_view;
mod directory;
mod edit_across_conversations;
mod hub_tray;
mod hub_tray_2;
mod latest_content;
mod message_actions_background;
mod message_reminders;
mod no_blocking_fallback;
mod older_messages_stay;
mod open_actions_background;
mod open_conversation;
mod open_conversation_2;
mod open_conversation_3;
mod open_read_receipts;
mod open_without_waiting;
mod own_org_presence;
mod pending_messages;
mod personal_call_rings;
mod personal_presence_read;
mod presence_choice_background;
mod presence_choice_round;
mod presence_publication;
mod provider_loss;
mod provider_replacement;
mod quiet_refresh;
mod teams_readable_text;
mod wake_on_result;
