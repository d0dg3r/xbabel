use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubOpenMode {
    Interactive,
    Check,
    Mcp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TeamsProbeStatus {
    Loading,
    NeedsSignIn,
    Connected,
}

/// The window that should be up when nothing temporary is borrowing the Session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SteadyTeamsWindow {
    Windowless,
    SignIn,
    Settings,
}

/// Per-Account window. A Call or MeetingStage remembers the steady mode it must restore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TeamsWindow {
    Steady(SteadyTeamsWindow),
    Call(SteadyTeamsWindow),
    Meeting(SteadyTeamsWindow),
}

fn steady_window(window: TeamsWindow) -> SteadyTeamsWindow {
    match window {
        TeamsWindow::Steady(mode) | TeamsWindow::Call(mode) | TeamsWindow::Meeting(mode) => mode,
    }
}

/// A missing token needs the sign-in window. A refused refresh stays put, except an expired
/// SPA refresh token (`AADSTS700084`) or Teams web asking to sign in again (the Teams Engine's
/// `TEAMS_ASKS_TO_SIGN_IN`): only a new sign-in from the page helps. A signed-in page that renews
/// its tokens itself (`TEAMS_RENEWS_ITSELF`) needs no window.
pub(crate) fn teams_no_fresh_token_needs_sign_in(message: &str) -> bool {
    if !message.contains("no fresh token") {
        return false;
    }
    if teams_page_must_sign_in_again(message) {
        return true;
    }
    !message.contains("invalid_grant")
        && !message.contains("interaction_required")
        && !message.contains("Teams web renews its tokens itself")
}

/// The page itself has to sign in again; the sign-in window stays up until a chat list works.
fn teams_page_must_sign_in_again(message: &str) -> bool {
    message.contains("AADSTS700084") || message.contains("Teams web asks to sign in again")
}

/// The Teams page is gone or stands on the Microsoft sign-in (the Teams Engine's
/// `SIGN_IN_PENDING`), so the sign-in window has to come back.
pub(crate) fn teams_browser_gap_needs_sign_in(message: &str) -> bool {
    message.contains("no open Teams or Outlook tab")
        || message.contains("no browser on ")
        || teams_page_waits_for_sign_in(message)
}

/// The page is there and waits for the user; once they signed in the window can close.
fn teams_page_waits_for_sign_in(message: &str) -> bool {
    message.contains("sign in in the browser window")
}

/// A test's stand-in for a finished background probe: it hands the window rules a status.
#[cfg(test)]
pub(crate) trait TeamsSessionStatusProbe: Send {
    fn status(&mut self, account_id: &AccountId, port: u16) -> TeamsProbeStatus;
}

/// Async events pumped from the background Tokio runtime into `HubController`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveTeamsEvent {
    SessionConnected {
        account_id: AccountId,
        kind: TeamsAccountKind,
        port: u16,
        msal_persisted: bool,
    },
    MsalKeyPersisted {
        account_id: AccountId,
        persisted: bool,
    },
    SessionFailed {
        account_id: AccountId,
        message: String,
    },
    OrgRealtimeMessage {
        account_id: AccountId,
        event: xbabel_teams::teams_engine::chatsvc::MessageEvent,
        line: Option<ChatLine>,
    },
    OrgTyping {
        account_id: AccountId,
        hint: xbabel_core::TypingHint,
        active: bool,
    },
    OrgPresence {
        account_id: AccountId,
        updates: Vec<xbabel_teams::org_realtime::OrgPresenceUpdate>,
    },
    CallEngineAttached {
        account_id: AccountId,
    },
    OrgChatAttached {
        account_id: AccountId,
    },
    Call {
        account_id: AccountId,
        event: xbabel_core::CallEvent,
    },
    /// A chat **Provider** finished an action or a background load (ADR-0038).
    ChatResultReady {
        account_id: AccountId,
    },
}

pub(crate) type LiveCallChannel = (
    tokio::sync::mpsc::UnboundedSender<xbabel_core::CallCommand>,
    tokio::sync::mpsc::UnboundedReceiver<xbabel_core::CallEvent>,
);

pub(crate) trait LiveTeamsBridge: Send {
    fn attach_session(&mut self, spec: &TeamsSessionSpec, port: u16);
    fn persist_msal_key(&mut self, account_id: &AccountId);
    fn detach_session(&mut self, account_id: &AccountId);
    fn take_call_channel(&mut self, _account_id: &AccountId) -> Option<LiveCallChannel> {
        None
    }
    /// The live event channel itself: chat **Provider**s wake the **Hub** through it, and the
    /// dev fixtures send their synthetic **Call** load.
    fn live_event_sender(&self) -> Option<tokio::sync::mpsc::UnboundedSender<LiveTeamsEvent>> {
        None
    }
    fn take_personal_chat(
        &mut self,
        _account_id: &AccountId,
    ) -> Option<xbabel_teams::personal_chat::TeamsPersonalLibraryChat> {
        None
    }
    fn take_personal_calling_session(
        &mut self,
        _account_id: &AccountId,
    ) -> Option<(
        tokio::runtime::Handle,
        xbabel_teams::teams_engine::session::Session,
    )> {
        None
    }
    fn take_org_chat(
        &mut self,
        _account_id: &AccountId,
    ) -> Option<xbabel_teams::org_chat::TeamsOrgLibraryChat> {
        None
    }
}

pub(crate) type CallEngineStarter = std::sync::Arc<
    dyn Fn(
            xbabel_teams::library_sessions::TeamsLibrarySession,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = Result<LiveCallChannel, ProviderError>> + Send>,
        > + Send
        + Sync,
>;

pub(crate) type SessionConnector = std::sync::Arc<
    dyn Fn(
            TeamsSessionSpec,
            u16,
        ) -> std::pin::Pin<
            Box<
                dyn std::future::Future<
                        Output = xbabel_teams::teams_engine::session::Result<
                            xbabel_teams::library_sessions::TeamsLibrarySession,
                        >,
                    > + Send,
            >,
        > + Send
        + Sync,
>;

/// Background Tokio bridge attaching Org (`session` + `poll_session`) and Personal library Sessions.
pub(crate) struct TokioLiveTeamsBridge {
    handle: tokio::runtime::Handle,
    sender: tokio::sync::mpsc::UnboundedSender<LiveTeamsEvent>,
    connector: SessionConnector,
    realtime_config: Option<xbabel_teams::teams_engine::chatsvc::RealtimeConfig>,
    call_starter: Option<CallEngineStarter>,
    tasks: HashMap<AccountId, tokio::task::JoinHandle<()>>,
    realtime_tasks:
        std::sync::Arc<std::sync::Mutex<HashMap<AccountId, tokio::task::JoinHandle<()>>>>,
    sessions: std::sync::Arc<
        tokio::sync::Mutex<HashMap<AccountId, xbabel_teams::library_sessions::TeamsLibrarySession>>,
    >,
    call_channels: std::sync::Arc<std::sync::Mutex<HashMap<AccountId, LiveCallChannel>>>,
    personal_chats: std::sync::Arc<
        std::sync::Mutex<HashMap<AccountId, xbabel_teams::personal_chat::TeamsPersonalLibraryChat>>,
    >,
    personal_calling: std::sync::Arc<
        std::sync::Mutex<
            HashMap<
                AccountId,
                (
                    tokio::runtime::Handle,
                    xbabel_teams::teams_engine::session::Session,
                ),
            >,
        >,
    >,
    org_chats: std::sync::Arc<
        std::sync::Mutex<HashMap<AccountId, xbabel_teams::org_chat::TeamsOrgLibraryChat>>,
    >,
    enable_live_chat_sessions: bool,
}

impl TokioLiveTeamsBridge {
    #[allow(dead_code)]
    pub(crate) fn new(
        handle: tokio::runtime::Handle,
        sender: tokio::sync::mpsc::UnboundedSender<LiveTeamsEvent>,
    ) -> Self {
        Self::with_connector(
            handle,
            sender,
            std::sync::Arc::new(|spec, devtools| {
                Box::pin(
                    xbabel_teams::library_sessions::TeamsLibrarySession::connect_pipe(
                        spec.account_id,
                        spec.kind,
                        devtools,
                    ),
                )
            }),
        )
        .with_realtime_config(xbabel_teams::org_realtime::org_chat_realtime_config())
        .with_call_starter(std::sync::Arc::new(|lib_session| {
            Box::pin(async move {
                let Some(poll_session) = lib_session.poll_session().cloned() else {
                    return Err(ProviderError::new("Org Session fehlt poll_session"));
                };
                let (ev_tx, ev_rx) = tokio::sync::mpsc::unbounded_channel();
                let cmd_tx = xbabel_teams::org_call::start_live_org_call_bridge(
                    lib_session.session().clone(),
                    poll_session,
                    ev_tx,
                )
                .await?;
                Ok((cmd_tx, ev_rx))
            })
        }))
        .with_live_chat_sessions()
    }

    pub(crate) fn with_connector(
        handle: tokio::runtime::Handle,
        sender: tokio::sync::mpsc::UnboundedSender<LiveTeamsEvent>,
        connector: SessionConnector,
    ) -> Self {
        Self {
            handle,
            sender,
            connector,
            realtime_config: None,
            call_starter: None,
            tasks: HashMap::new(),
            realtime_tasks: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
            sessions: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            call_channels: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
            personal_chats: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
            personal_calling: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
            org_chats: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
            enable_live_chat_sessions: false,
        }
    }

    pub(crate) fn with_live_chat_sessions(mut self) -> Self {
        self.enable_live_chat_sessions = true;
        self
    }

    pub(crate) fn with_realtime_config(
        mut self,
        config: xbabel_teams::teams_engine::chatsvc::RealtimeConfig,
    ) -> Self {
        self.realtime_config = Some(config);
        self
    }

    pub(crate) fn with_call_starter(mut self, starter: CallEngineStarter) -> Self {
        self.call_starter = Some(starter);
        self
    }
}

impl LiveTeamsBridge for TokioLiveTeamsBridge {
    fn attach_session(&mut self, spec: &TeamsSessionSpec, port: u16) {
        if let Some(existing) = self.tasks.remove(&spec.account_id) {
            existing.abort();
        }
        if let Some(existing) = self
            .realtime_tasks
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .remove(&spec.account_id)
        {
            existing.abort();
        }
        let spec = spec.clone();
        let task_account_id = spec.account_id.clone();
        let account_id = spec.account_id.clone();
        let kind = spec.kind;
        let sender = self.sender.clone();
        let connector = std::sync::Arc::clone(&self.connector);
        let call_starter = self.call_starter.clone();
        let sessions = std::sync::Arc::clone(&self.sessions);
        let realtime_config = self.realtime_config.clone();
        let realtime_tasks = std::sync::Arc::clone(&self.realtime_tasks);
        let call_channels = std::sync::Arc::clone(&self.call_channels);
        let personal_chats = std::sync::Arc::clone(&self.personal_chats);
        let personal_calling = std::sync::Arc::clone(&self.personal_calling);
        let org_chats = std::sync::Arc::clone(&self.org_chats);
        let enable_live_chat_sessions = self.enable_live_chat_sessions;
        let handle = self.handle.clone();
        let task = self.handle.spawn(async move {
            match connector(spec, port).await {
                Ok(lib_session) => {
                    let msal_persisted = match lib_session.persist_msal_key().await {
                        Ok(persisted) => persisted,
                        Err(err) => {
                            let _ = sender.send(LiveTeamsEvent::SessionFailed {
                                account_id,
                                message: err.to_string(),
                            });
                            return;
                        }
                    };
                    let session_for_realtime = lib_session.session().clone();
                    sessions
                        .lock()
                        .await
                        .insert(account_id.clone(), lib_session.clone());
                    if enable_live_chat_sessions && kind == TeamsAccountKind::Personal {
                        let personal_chat =
                            xbabel_teams::personal_chat::TeamsPersonalLibraryChat::live_session(
                                account_id.clone(),
                                handle.clone(),
                                lib_session.session().clone(),
                            );
                        personal_chats
                            .lock()
                            .expect("personal_chats lock")
                            .insert(account_id.clone(), personal_chat);
                    }
                    let _ = sender.send(LiveTeamsEvent::SessionConnected {
                        account_id: account_id.clone(),
                        kind,
                        port,
                        msal_persisted,
                    });
                    if kind == TeamsAccountKind::Personal {
                        let trouter_session = session_for_realtime.clone();
                        handle.spawn(async move {
                            let _ = xbabel_teams::personal_call::start_personal_calling_trouter(
                                &trouter_session,
                            )
                            .await;
                            let parked =
                                xbabel_teams::personal_call::settle_personal_page_park_on_attach(
                                    &trouter_session,
                                )
                                .await;
                            if let Err(err) = parked {
                                use xbabel_core::diagnostics as diag;
                                diag::record(diag::DiagnosticEvent {
                                    level: diag::DiagnosticLevel::Warn,
                                    subsystem: "calling",
                                    message: err.message,
                                    provider: Some("teams-personal".into()),
                                    account: None,
                                    code: Some("personal_page_park_failed".into()),
                                    host: None,
                                });
                            }
                        });
                        personal_calling
                            .lock()
                            .expect("personal_calling lock")
                            .insert(
                                account_id.clone(),
                                (handle.clone(), lib_session.session().clone()),
                            );
                    }
                    if kind == TeamsAccountKind::Org {
                        if enable_live_chat_sessions {
                            let dir_session = lib_session.session().clone();
                            let dir_account_id = account_id.clone();
                            let dir_org_chats = std::sync::Arc::clone(&org_chats);
                            let dir_sender = sender.clone();
                            let fetch_handle = handle.clone();
                            handle.spawn(async move {
                                match xbabel_teams::org_chat::resolve_org_search_identity(
                                    &dir_session,
                                )
                                .await
                                {
                                    Err(err) => {
                                        let _ = dir_sender.send(LiveTeamsEvent::SessionFailed {
                                            account_id: dir_account_id,
                                            message: err.message,
                                        });
                                    }
                                    Ok((identity, display_name)) => {
                                    // Page fetch keeps a non-Send chatsvc transport; run it on this worker.
                                    let fetched = tokio::task::block_in_place(|| {
                                        fetch_handle.block_on(
                                            xbabel_teams::org_chat::TeamsOrgLibraryChat::attach_live_session(
                                                dir_session,
                                                dir_account_id.clone(),
                                                identity,
                                                display_name,
                                            ),
                                        )
                                    });
                                    match fetched {
                                        Ok(org_chat) => {
                                            dir_org_chats
                                                .lock()
                                                .expect("org_chats lock")
                                                .insert(dir_account_id.clone(), org_chat);
                                            let _ = dir_sender.send(LiveTeamsEvent::OrgChatAttached {
                                                account_id: dir_account_id,
                                            });
                                        }
                                        Err(err) => {
                                            let _ = dir_sender.send(LiveTeamsEvent::SessionFailed {
                                                account_id: dir_account_id,
                                                message: err.message,
                                            });
                                        }
                                    }
                                    }
                                }
                            });
                        }
                        if let Some(rt_config) = realtime_config {
                            let rt_account_id = account_id.clone();
                            let rt_sender = sender.clone();
                            let rt_handle = handle.spawn(async move {
                                run_org_chat_realtime(
                                    rt_account_id,
                                    session_for_realtime,
                                    rt_config,
                                    rt_sender,
                                )
                                .await;
                            });
                            if let Some(previous) = realtime_tasks
                                .lock()
                                .unwrap_or_else(|err| err.into_inner())
                                .insert(account_id.clone(), rt_handle)
                            {
                                previous.abort();
                            }
                        }
                        if let Some(starter) = call_starter {
                            match starter(lib_session).await {
                                Ok((cmd_tx, mut engine_ev_rx)) => {
                                    let (fwd_tx, fwd_rx) = tokio::sync::mpsc::unbounded_channel();
                                    call_channels
                                        .lock()
                                        .expect("call_channels lock")
                                        .insert(account_id.clone(), (cmd_tx, fwd_rx));
                                    let _ = sender.send(LiveTeamsEvent::CallEngineAttached {
                                        account_id: account_id.clone(),
                                    });
                                    let live_sender = sender.clone();
                                    let pump_account = account_id.clone();
                                    handle.spawn(async move {
                                        while let Some(event) = engine_ev_rx.recv().await {
                                            let _ = fwd_tx.send(event.clone());
                                            let _ = live_sender.send(LiveTeamsEvent::Call {
                                                account_id: pump_account.clone(),
                                                event,
                                            });
                                        }
                                    });
                                }
                                Err(err) => {
                                    let _ = sender.send(LiveTeamsEvent::SessionFailed {
                                        account_id,
                                        message: err.message,
                                    });
                                }
                            }
                        }
                    }
                }
                Err(err) => {
                    let _ = sender.send(LiveTeamsEvent::SessionFailed {
                        account_id,
                        message: err.to_string(),
                    });
                }
            }
        });
        self.tasks.insert(task_account_id, task);
    }

    fn persist_msal_key(&mut self, account_id: &AccountId) {
        let account_id = account_id.clone();
        let sender = self.sender.clone();
        let sessions = std::sync::Arc::clone(&self.sessions);
        self.handle.spawn(async move {
            let maybe_session = sessions.lock().await.get(&account_id).cloned();
            if let Some(lib_session) = maybe_session {
                match lib_session.persist_msal_key().await {
                    Ok(persisted) => {
                        let _ = sender.send(LiveTeamsEvent::MsalKeyPersisted {
                            account_id,
                            persisted,
                        });
                    }
                    Err(err) => {
                        let _ = sender.send(LiveTeamsEvent::SessionFailed {
                            account_id,
                            message: err.to_string(),
                        });
                    }
                }
            }
        });
    }

    fn detach_session(&mut self, account_id: &AccountId) {
        if let Some(task) = self.tasks.remove(account_id) {
            task.abort();
        }
        if let Some(task) = self
            .realtime_tasks
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .remove(account_id)
        {
            task.abort();
        }
        self.call_channels
            .lock()
            .expect("call_channels lock")
            .remove(account_id);
        self.personal_chats
            .lock()
            .expect("personal_chats lock")
            .remove(account_id);
        self.personal_calling
            .lock()
            .expect("personal_calling lock")
            .remove(account_id);
        self.org_chats
            .lock()
            .expect("org_chats lock")
            .remove(account_id);
        let account_id = account_id.clone();
        let sessions = std::sync::Arc::clone(&self.sessions);
        self.handle.spawn(async move {
            sessions.lock().await.remove(&account_id);
        });
    }

    fn live_event_sender(&self) -> Option<tokio::sync::mpsc::UnboundedSender<LiveTeamsEvent>> {
        Some(self.sender.clone())
    }

    fn take_call_channel(&mut self, account_id: &AccountId) -> Option<LiveCallChannel> {
        self.call_channels
            .lock()
            .expect("call_channels lock")
            .remove(account_id)
    }

    fn take_personal_chat(
        &mut self,
        account_id: &AccountId,
    ) -> Option<xbabel_teams::personal_chat::TeamsPersonalLibraryChat> {
        self.personal_chats
            .lock()
            .expect("personal_chats lock")
            .remove(account_id)
    }

    fn take_personal_calling_session(
        &mut self,
        account_id: &AccountId,
    ) -> Option<(
        tokio::runtime::Handle,
        xbabel_teams::teams_engine::session::Session,
    )> {
        self.personal_calling
            .lock()
            .expect("personal_calling lock")
            .remove(account_id)
    }

    fn take_org_chat(
        &mut self,
        account_id: &AccountId,
    ) -> Option<xbabel_teams::org_chat::TeamsOrgLibraryChat> {
        self.org_chats
            .lock()
            .expect("org_chats lock")
            .remove(account_id)
    }
}

async fn run_org_chat_realtime(
    account_id: AccountId,
    session: xbabel_teams::teams_engine::session::Session,
    config: xbabel_teams::teams_engine::chatsvc::RealtimeConfig,
    sender: tokio::sync::mpsc::UnboundedSender<LiveTeamsEvent>,
) {
    use xbabel_teams::org_chat::{fetch_org_message_for_session, resolve_org_search_identity};
    use xbabel_teams::org_realtime::{OrgChatRealtime, OrgRealtimeEvent};
    use xbabel_teams::teams_engine::chatsvc::EventKind;

    let Ok(mut realtime) = OrgChatRealtime::start_with_config(&session, config).await else {
        return;
    };
    // The signed-in user's id marks their own live messages (a send echo, another device).
    // Without it every live message would read as the other side's.
    let my_user_id = std::sync::Arc::new(
        resolve_org_search_identity(&session)
            .await
            .map(|(identity, _)| identity.user_id)
            .unwrap_or_default(),
    );
    while let Some(event) = realtime.recv().await {
        match event {
            OrgRealtimeEvent::Message(message) => {
                let msg_session = session.clone();
                let msg_account_id = account_id.clone();
                let msg_sender = sender.clone();
                let msg_user_id = std::sync::Arc::clone(&my_user_id);
                tokio::spawn(async move {
                    let line = if matches!(
                        message.kind,
                        EventKind::NewMessage | EventKind::MessageUpdate
                    ) && let Some(conversation_id) =
                        message.conversation_id.as_deref()
                        && let Some(message_id) = message.message_id.as_deref()
                    {
                        fetch_org_message_for_session(
                            &msg_session,
                            conversation_id,
                            message_id,
                            &msg_user_id,
                        )
                        .await
                        .ok()
                        .flatten()
                    } else {
                        None
                    };
                    let _ = msg_sender.send(LiveTeamsEvent::OrgRealtimeMessage {
                        account_id: msg_account_id,
                        event: message,
                        line,
                    });
                });
            }
            OrgRealtimeEvent::Typing { hint, active } => {
                if sender
                    .send(LiveTeamsEvent::OrgTyping {
                        account_id: account_id.clone(),
                        hint,
                        active,
                    })
                    .is_err()
                {
                    break;
                }
            }
            OrgRealtimeEvent::Presence(updates) => {
                if sender
                    .send(LiveTeamsEvent::OrgPresence {
                        account_id: account_id.clone(),
                        updates,
                    })
                    .is_err()
                {
                    break;
                }
            }
            OrgRealtimeEvent::Status(_) | OrgRealtimeEvent::Endpoint(_) => {}
        }
    }
    realtime.stop().await;
}

impl HubController {
    pub(crate) fn set_live_teams_bridge(&mut self, bridge: Box<dyn LiveTeamsBridge>) {
        self.live_teams_bridge = Some(bridge);
        self.hand_chat_result_wakers();
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn attach_live_teams_bridge(
        &mut self,
        bridge: Box<dyn LiveTeamsBridge>,
        rx: tokio::sync::mpsc::UnboundedReceiver<LiveTeamsEvent>,
    ) {
        self.live_teams_bridge = Some(bridge);
        self.live_teams_rx = Some(rx);
        self.hand_chat_result_wakers();
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn pump_live_teams_events(&mut self) -> usize {
        let mut drained = Vec::new();
        if let Some(rx) = self.live_teams_rx.as_mut() {
            while let Ok(event) = rx.try_recv() {
                drained.push(event);
            }
        }
        let count = drained.len();
        for event in drained {
            self.apply_live_teams_event(event);
        }
        count
    }

    pub(crate) fn apply_live_teams_event(&mut self, event: LiveTeamsEvent) {
        match event {
            LiveTeamsEvent::SessionConnected {
                account_id,
                kind,
                port: _,
                msal_persisted,
            } => {
                self.observed_health
                    .insert(account_id.clone(), SessionHealth::Connected);
                if kind == TeamsAccountKind::Personal
                    && let Some(personal_chat) = self
                        .live_teams_bridge
                        .as_mut()
                        .and_then(|bridge| bridge.take_personal_chat(&account_id))
                {
                    self.apply_personal_library_chat(personal_chat);
                }
                if kind == TeamsAccountKind::Personal
                    && let Some((runtime, session)) = self
                        .live_teams_bridge
                        .as_mut()
                        .and_then(|bridge| bridge.take_personal_calling_session(&account_id))
                {
                    let gate = self
                        .call_providers
                        .iter()
                        .find(|provider| provider.account_id() == &account_id)
                        .is_none_or(|provider| !provider.audio_call_ready());
                    if gate {
                        self.attach_personal_library_call(
                            xbabel_teams::personal_call::TeamsPersonalLibraryCall::with_transport(
                                account_id.clone(),
                                xbabel_teams::personal_call::LivePersonalCallTransport::from_session(
                                    runtime, session,
                                ),
                            ),
                        );
                    }
                }
                if self.teams_start_errors.remove(&account_id).is_some() {
                    self.chat_error = self.teams_start_errors.values().next().cloned();
                }
                if msal_persisted {
                    self.teams_msal_persisted.insert(account_id);
                }
            }
            LiveTeamsEvent::MsalKeyPersisted {
                account_id,
                persisted,
            } => {
                if persisted {
                    self.teams_msal_persisted.insert(account_id);
                }
            }
            LiveTeamsEvent::SessionFailed {
                account_id,
                message,
            } => {
                #[cfg(feature = "screenshot-fixtures")]
                if self.dev_fixture_stands_in_for(&account_id) {
                    return;
                }
                self.observed_health
                    .insert(account_id.clone(), SessionHealth::Offline);
                self.teams_start_errors
                    .insert(account_id.clone(), message.clone());
                self.chat_error = Some(message.clone());
                self.status_error_origin.session = Some((account_id.clone(), message.clone()));
                self.note_teams_chat_token_failure(&account_id, &message);
            }
            LiveTeamsEvent::OrgRealtimeMessage {
                account_id,
                event,
                line,
            } => {
                self.apply_org_realtime_message(&account_id, &event, line);
            }
            LiveTeamsEvent::OrgTyping {
                account_id,
                hint,
                active,
            } => {
                self.apply_org_typing(&account_id, hint, active);
            }
            LiveTeamsEvent::OrgPresence {
                account_id,
                updates,
            } => {
                self.apply_org_presence(&account_id, updates);
            }
            LiveTeamsEvent::CallEngineAttached { account_id } => {
                if !self.library_call_accounts.contains(&account_id)
                    && let Some((cmd_tx, ev_rx)) = self
                        .live_teams_bridge
                        .as_mut()
                        .and_then(|bridge| bridge.take_call_channel(&account_id))
                {
                    self.library_call_accounts.insert(account_id.clone());
                    self.attach_call_provider(Box::new(
                        xbabel_teams::org_call::TeamsOrgLiveCallProvider::new(
                            account_id, cmd_tx, ev_rx,
                        ),
                    ));
                }
            }
            LiveTeamsEvent::OrgChatAttached { account_id } => {
                if let Some(org_chat) = self
                    .live_teams_bridge
                    .as_mut()
                    .and_then(|bridge| bridge.take_org_chat(&account_id))
                {
                    self.apply_org_library_chat(org_chat);
                }
            }
            LiveTeamsEvent::Call { account_id, event } => {
                if let Some(provider) = self
                    .call_providers
                    .iter_mut()
                    .find(|provider| provider.account_id() == &account_id)
                {
                    let _ = provider.drain_call_events();
                }
                self.apply_call_event(account_id, event);
            }
            LiveTeamsEvent::ChatResultReady { account_id: _ } => {
                self.take_chat_results();
            }
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn teams_msal_persisted(&self, account_id: &AccountId) -> bool {
        self.teams_msal_persisted.contains(account_id)
    }

    pub(crate) fn attach_teams_runtime(&mut self, runtime: TeamsSessionManager) {
        self.teams_runtime = Some(runtime);
    }

    pub(crate) fn teams_runtime(&self) -> &TeamsSessionManager {
        self.teams_runtime
            .as_ref()
            .expect("Teams runtime is attached for an interactive Hub")
    }

    pub(crate) fn teams_runtime_mut(&mut self) -> &mut TeamsSessionManager {
        self.teams_runtime
            .as_mut()
            .expect("Teams runtime is attached for an interactive Hub")
    }

    pub(crate) fn teams_start_status(&self, account_id: &AccountId) -> Option<String> {
        self.teams_start_errors.get(account_id).cloned()
    }

    pub(super) fn teams_window_mode(&self, account_id: &AccountId) -> TeamsWindow {
        self.teams_window
            .get(account_id)
            .copied()
            .unwrap_or(TeamsWindow::Steady(SteadyTeamsWindow::Windowless))
    }

    pub(crate) fn teams_meeting_window(&self, account_id: &AccountId) -> bool {
        matches!(
            self.teams_window.get(account_id),
            Some(TeamsWindow::Meeting(_))
        )
    }

    pub(super) fn remember_window(&mut self, account_id: &AccountId, window: TeamsWindow) {
        if steady_window(window) == SteadyTeamsWindow::Windowless
            && matches!(window, TeamsWindow::Steady(_))
        {
            self.teams_window.remove(account_id);
        } else {
            self.teams_window.insert(account_id.clone(), window);
        }
    }

    /// Applies one finished probe reading to a running Session's window.
    pub(super) fn apply_teams_probe_status(
        &mut self,
        account_id: &AccountId,
        status: TeamsProbeStatus,
    ) {
        if !self.live_ports.contains_key(account_id) {
            return;
        }
        self.teams_probe_status.insert(account_id.clone(), status);
        match status {
            TeamsProbeStatus::NeedsSignIn => self.open_sign_in_window(account_id),
            TeamsProbeStatus::Connected => {
                let gap = self.forget_browser_gap(account_id);
                if !self.teams_msal_persisted.contains(account_id)
                    && let Some(bridge) = self.live_teams_bridge.as_mut()
                {
                    bridge.persist_msal_key(account_id);
                }
                if self.teams_window_mode(account_id)
                    == TeamsWindow::Steady(SteadyTeamsWindow::SignIn)
                    && !self.teams_spa_reauth.contains(account_id)
                    && !self.teams_browser_hold.contains(account_id)
                {
                    self.restart_windowless_after_sign_in(account_id);
                } else if gap {
                    self.attach_again_after_sign_in(account_id);
                }
            }
            TeamsProbeStatus::Loading => {}
        }
    }

    /// A missing-tab failure from before the page was up is stale once the probe sees it open.
    /// `true` when there was one: the bridge gave up and is not connected.
    fn forget_browser_gap(&mut self, account_id: &AccountId) -> bool {
        let gap = self
            .teams_start_errors
            .get(account_id)
            .is_some_and(|message| teams_browser_gap_needs_sign_in(message));
        if !gap {
            return false;
        }
        self.teams_start_errors.remove(account_id);
        if self
            .chat_error
            .as_deref()
            .is_some_and(teams_browser_gap_needs_sign_in)
        {
            self.chat_error = self.teams_start_errors.values().next().cloned();
        }
        true
    }

    /// The window stays, so no start connects the bridge again. A pending start does it itself.
    fn attach_again_after_sign_in(&mut self, account_id: &AccountId) {
        let pending = self
            .teams_runtime
            .as_ref()
            .is_some_and(|runtime| runtime.session_start_pending(account_id));
        if !pending && let Some(port) = self.live_ports.get(account_id).copied() {
            self.note_live_session(account_id.clone(), port);
        }
    }

    fn open_sign_in_window(&mut self, account_id: &AccountId) {
        let current = self.teams_window_mode(account_id);
        if matches!(
            steady_window(current),
            SteadyTeamsWindow::Settings | SteadyTeamsWindow::SignIn
        ) {
            return;
        }
        let next = match current {
            TeamsWindow::Call(_) => TeamsWindow::Call(SteadyTeamsWindow::SignIn),
            TeamsWindow::Meeting(_) => TeamsWindow::Meeting(SteadyTeamsWindow::SignIn),
            TeamsWindow::Steady(_) => TeamsWindow::Steady(SteadyTeamsWindow::SignIn),
        };
        // The start control opened this window; only a missing Teams tab needs a new Chromium.
        if !self.teams_browser_hold.contains(account_id) && self.shows_kept_teams_window(account_id)
        {
            self.remember_window(account_id, next);
            return;
        }
        if self
            .begin_teams_restart(account_id, TeamsLaunchMode::Visible, None)
            .is_ok()
        {
            self.remember_window(account_id, next);
        }
    }

    /// Chat could not get a token. An expired SPA refresh token keeps the sign-in window up
    /// even while the Teams page URL still looks connected. While a restart of this Account is
    /// pending the failure came from the stopped Chromium and leaves that restart alone.
    pub(crate) fn note_teams_chat_token_failure(&mut self, account_id: &AccountId, message: &str) {
        if self
            .teams_runtime
            .as_ref()
            .is_some_and(|runtime| runtime.session_start_pending(account_id))
        {
            return;
        }
        if teams_page_must_sign_in_again(message) {
            self.teams_spa_reauth.insert(account_id.clone());
        }
        if teams_browser_gap_needs_sign_in(message)
            && self.teams_probe_status.get(account_id) == Some(&TeamsProbeStatus::Connected)
        {
            return;
        }
        if !teams_no_fresh_token_needs_sign_in(message) && !teams_browser_gap_needs_sign_in(message)
        {
            return;
        }
        if teams_browser_gap_needs_sign_in(message) && !teams_page_waits_for_sign_in(message) {
            self.teams_browser_hold.insert(account_id.clone());
        }
        self.open_sign_in_window(account_id);
    }

    /// A chat list succeeded after an expired SPA refresh, so the sign-in window can close.
    pub(crate) fn note_teams_chat_list_recovered(&mut self, account_id: &AccountId) {
        if !self.teams_spa_reauth.remove(account_id) {
            return;
        }
        if self.teams_window_mode(account_id) == TeamsWindow::Steady(SteadyTeamsWindow::SignIn) {
            self.restart_windowless_after_sign_in(account_id);
        }
    }

    fn restart_windowless_after_sign_in(&mut self, account_id: &AccountId) {
        self.remember_window(
            account_id,
            TeamsWindow::Steady(SteadyTeamsWindow::Windowless),
        );
        let _ = self.begin_teams_restart(account_id, TeamsLaunchMode::Headless, None);
    }

    /// Stop leaves this Account down for the rest of the run.
    pub(crate) fn stop_teams_account(&mut self, account_id: &AccountId) {
        self.stop_teams_session(account_id);
        self.mark_account_down(account_id);
    }

    /// A closed window or a process that exits on its own leaves that Account down.
    pub(crate) fn reconcile_teams_processes(&mut self) {
        let Some(teams) = self.teams_runtime.as_mut() else {
            return;
        };
        let exited = teams.take_exited();
        for account_id in exited {
            self.mark_account_down(&account_id);
        }
    }

    /// A Call on the Teams client needs the window for picture and sound.
    pub(crate) fn show_teams_client_call_window(&mut self, account_id: &AccountId) {
        if self.teams_runtime.is_none()
            || self.session_use(account_id) == SessionUse::BorrowedByMeeting
        {
            return;
        }
        let remembered = steady_window(self.teams_window_mode(account_id));
        if self
            .begin_teams_restart(account_id, TeamsLaunchMode::Visible, None)
            .is_ok()
        {
            self.remember_window(account_id, TeamsWindow::Call(remembered));
        }
    }

    /// Ending the Call returns the mode from before the Call, including a Settings or sign-in window.
    pub(crate) fn restore_window_after_call(&mut self, account_id: &AccountId) {
        let TeamsWindow::Call(remembered) = self.teams_window_mode(account_id) else {
            return;
        };
        self.remember_window(account_id, TeamsWindow::Steady(remembered));
        if remembered != SteadyTeamsWindow::Windowless {
            return;
        }
        let _ = self.begin_teams_restart(account_id, TeamsLaunchMode::Headless, None);
    }

    /// A Teams meeting shows this Account's one Session on the meeting URL.
    pub(crate) fn show_borrowed_teams_meeting(
        &mut self,
        account_id: &AccountId,
        meeting_url: &str,
    ) -> Result<(), ProviderError> {
        let remembered = steady_window(self.teams_window_mode(account_id));
        self.begin_teams_restart(account_id, TeamsLaunchMode::Visible, Some(meeting_url))?;
        self.remember_window(account_id, TeamsWindow::Meeting(remembered));
        Ok(())
    }

    /// Leaving a borrowed MeetingStage returns the mode from before the borrow.
    pub(crate) fn restore_windowless_after_borrow(
        &mut self,
        account_id: &AccountId,
    ) -> Result<(), ProviderError> {
        let TeamsWindow::Meeting(remembered) = self.teams_window_mode(account_id) else {
            return Ok(());
        };
        let mode = if remembered == SteadyTeamsWindow::Windowless {
            TeamsLaunchMode::Headless
        } else {
            TeamsLaunchMode::Visible
        };
        self.begin_teams_restart(account_id, mode, None)?;
        self.remember_window(account_id, TeamsWindow::Steady(remembered));
        Ok(())
    }

    fn mark_account_down(&mut self, account_id: &AccountId) {
        if let Some(bridge) = self.live_teams_bridge.as_mut() {
            bridge.detach_session(account_id);
        }
        self.teams_msal_persisted.remove(account_id);
        self.teams_spa_reauth.remove(account_id);
        self.teams_browser_hold.remove(account_id);
        self.live_ports.remove(account_id);
        self.teams_window.remove(account_id);
        self.teams_probe_status.remove(account_id);
        self.library_chat_accounts.remove(account_id);
        self.library_presence_accounts.remove(account_id);
        self.library_call_accounts.remove(account_id);
        self.detach_chat_provider(account_id);
        self.fail_waiting_sends(account_id);
        self.fail_history_loads(account_id);
        self.call_providers
            .retain(|provider| provider.account_id() != account_id);
        self.presence_providers
            .retain(|provider| provider.account_id() != account_id);
        self.call
            .session_use
            .insert(account_id.clone(), SessionUse::Down);
    }

    pub(crate) fn chats_and_calls_offer_start_control(&self, account_id: &AccountId) -> bool {
        self.session_use(account_id) == SessionUse::Down
            || matches!(
                self.teams_probe_status.get(account_id),
                Some(TeamsProbeStatus::NeedsSignIn)
            )
    }

    /// Interactive open starts one windowless Teams Session per configured Account.
    pub(crate) fn open_hub(&mut self, mode: HubOpenMode) {
        match mode {
            HubOpenMode::Interactive => {
                self.teams_window.clear();
                self.teams_probe_status.clear();
                self.begin_windowless_teams_sessions();
            }
            HubOpenMode::Check | HubOpenMode::Mcp => {}
        }
    }
}

#[cfg(test)]
#[path = "session_lifecycle_tests/mod.rs"]
mod tests;
