use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager, install_runtime_graph_token};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubOpenMode {
    Interactive,
    Check,
    Mcp,
}

pub(crate) trait TeamsGraphProbe: Send {
    fn graph_token(&mut self, account_id: &AccountId, port: u16) -> Option<String>;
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
/// SPA refresh token (`AADSTS700084`): Microsoft requires a new sign-in from the page.
pub(crate) fn teams_no_fresh_token_needs_sign_in(message: &str) -> bool {
    if !message.contains("no fresh token") {
        return false;
    }
    if message.contains("AADSTS700084") {
        return true;
    }
    !message.contains("invalid_grant") && !message.contains("interaction_required")
}

/// The Teams page is gone, so the sign-in window has to come back.
pub(crate) fn teams_browser_gap_needs_sign_in(message: &str) -> bool {
    message.contains("no open Teams or Outlook tab") || message.contains("no browser on ")
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) trait TeamsSessionStatusProbe: Send {
    fn status(&mut self, account_id: &AccountId, port: u16) -> TeamsProbeStatus;
}

pub struct CdpGraphProbe;

/// Reads the live Teams page. A page that is not ready stays `Loading`.
pub struct CdpSessionProbe;

impl TeamsSessionStatusProbe for CdpSessionProbe {
    fn status(&mut self, _account_id: &AccountId, port: u16) -> TeamsProbeStatus {
        let Ok(probe) = xbabel_teams::session::probe_teams_session(port) else {
            return TeamsProbeStatus::Loading;
        };
        match probe.session_health() {
            SessionHealth::Connected => TeamsProbeStatus::Connected,
            SessionHealth::NeedsSignIn => TeamsProbeStatus::NeedsSignIn,
            SessionHealth::Offline => TeamsProbeStatus::Loading,
        }
    }
}

impl TeamsGraphProbe for CdpGraphProbe {
    fn graph_token(&mut self, _account_id: &AccountId, port: u16) -> Option<String> {
        xbabel_teams::session::read_graph_access_token(port)
            .ok()
            .flatten()
    }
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
            std::sync::Arc::new(|spec, port| {
                Box::pin(
                    xbabel_teams::library_sessions::TeamsLibrarySession::connect_cdp(
                        spec.account_id,
                        spec.kind,
                        port,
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
    use xbabel_teams::org_chat::fetch_org_message_for_session;
    use xbabel_teams::org_realtime::{OrgChatRealtime, OrgRealtimeEvent};
    use xbabel_teams::teams_engine::chatsvc::EventKind;

    let Ok(mut realtime) = OrgChatRealtime::start_with_config(&session, config).await else {
        return;
    };
    while let Some(event) = realtime.recv().await {
        match event {
            OrgRealtimeEvent::Message(message) => {
                let msg_session = session.clone();
                let msg_account_id = account_id.clone();
                let msg_sender = sender.clone();
                tokio::spawn(async move {
                    let line = if matches!(
                        message.kind,
                        EventKind::NewMessage | EventKind::MessageUpdate
                    ) && let Some(conversation_id) =
                        message.conversation_id.as_deref()
                        && let Some(message_id) = message.message_id.as_deref()
                    {
                        fetch_org_message_for_session(&msg_session, conversation_id, message_id)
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
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn attach_live_teams_bridge(
        &mut self,
        bridge: Box<dyn LiveTeamsBridge>,
        rx: tokio::sync::mpsc::UnboundedReceiver<LiveTeamsEvent>,
    ) {
        self.live_teams_bridge = Some(bridge);
        self.live_teams_rx = Some(rx);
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
                self.observed_health
                    .insert(account_id.clone(), SessionHealth::Offline);
                self.teams_start_errors
                    .insert(account_id.clone(), message.clone());
                self.chat_error = Some(message.clone());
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
                account_id: _,
                hint,
                active,
            } => {
                self.apply_org_typing(hint, active);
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

    pub(crate) fn set_teams_graph_probe(&mut self, probe: Box<dyn TeamsGraphProbe>) {
        self.teams_graph_probe = Some(probe);
    }

    /// Re-reads Graph tokens from the live Teams page when Outlook sync got `Invalid token lifetime`.
    pub(crate) fn renew_graph_tokens_after_outlook_lifetime_errors(
        &mut self,
        errors: &[SourceSyncError],
    ) -> usize {
        use xbabel_calendar::outlook::outlook_token_lifetime_invalid;

        let mut renewed = 0usize;
        let mut seen = HashSet::new();
        for error in errors {
            if !outlook_token_lifetime_invalid(&error.message) {
                continue;
            }
            let Some(source) = self
                .config
                .calendar_sources
                .iter()
                .find(|source| source.id == error.source_id)
            else {
                continue;
            };
            if source.kind != CalendarSourceKind::OutlookTeams {
                continue;
            }
            let account_id = source.account_id.clone();
            if !seen.insert(account_id.clone()) {
                continue;
            }
            let Some(port) = self.live_ports.get(&account_id).copied() else {
                continue;
            };
            let token = if let Some(probe) = self.teams_graph_probe.as_mut() {
                probe.graph_token(&account_id, port)
            } else {
                CdpGraphProbe.graph_token(&account_id, port)
            };
            let Some(token) = token else {
                continue;
            };
            if install_runtime_graph_token(&mut *self.secrets, &account_id, &token).is_ok() {
                renewed += 1;
            }
        }
        renewed
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn set_teams_session_probe(&mut self, probe: Box<dyn TeamsSessionStatusProbe>) {
        self.teams_session_probe = Some(probe);
    }

    fn teams_window_mode(&self, account_id: &AccountId) -> TeamsWindow {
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

    /// One Chromium per Account. `entry_url` is the meeting URL while a MeetingStage borrows it.
    fn relaunch_teams(
        &mut self,
        account_id: &AccountId,
        mode: TeamsLaunchMode,
        entry_url: Option<&str>,
    ) -> Result<u16, ProviderError> {
        let spec = self
            .teams_session_specs()
            .into_iter()
            .find(|spec| &spec.account_id == account_id)
            .ok_or_else(|| ProviderError::new(self.settings_teams_account_missing()))?;
        let missing_session = self.settings_teams_session_missing();
        let teams = self
            .teams_runtime
            .as_mut()
            .ok_or_else(|| ProviderError::new(missing_session))?;
        let port = match entry_url {
            Some(url) => teams.start_session_at(&spec, mode, url)?,
            None => teams.start_session(&spec, mode)?,
        };
        self.note_live_session(account_id.clone(), port);
        Ok(port)
    }

    fn remember_window(&mut self, account_id: &AccountId, window: TeamsWindow) {
        if steady_window(window) == SteadyTeamsWindow::Windowless
            && matches!(window, TeamsWindow::Steady(_))
        {
            self.teams_window.remove(account_id);
        } else {
            self.teams_window.insert(account_id.clone(), window);
        }
    }

    /// Applies one probe reading for a running Session.
    pub(crate) fn apply_teams_session_probe(&mut self, account_id: &AccountId) {
        let Some(port) = self.live_ports.get(account_id).copied() else {
            return;
        };
        let Some(probe) = self.teams_session_probe.as_mut() else {
            return;
        };
        let status = probe.status(account_id, port);
        self.teams_probe_status.insert(account_id.clone(), status);
        match status {
            TeamsProbeStatus::NeedsSignIn => self.open_sign_in_window(account_id),
            TeamsProbeStatus::Connected => {
                self.forget_browser_gap(account_id);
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
                }
            }
            TeamsProbeStatus::Loading => {}
        }
    }

    /// A missing-tab failure from before the page was up is stale once the probe sees it open.
    fn forget_browser_gap(&mut self, account_id: &AccountId) {
        let gap = self
            .teams_start_errors
            .get(account_id)
            .is_some_and(|message| teams_browser_gap_needs_sign_in(message));
        if !gap {
            return;
        }
        self.teams_start_errors.remove(account_id);
        if self
            .chat_error
            .as_deref()
            .is_some_and(teams_browser_gap_needs_sign_in)
        {
            self.chat_error = self.teams_start_errors.values().next().cloned();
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
        if self
            .relaunch_teams(account_id, TeamsLaunchMode::Visible, None)
            .is_ok()
        {
            self.remember_window(account_id, next);
        }
    }

    /// Chat could not get a token. An expired SPA refresh token keeps the sign-in window up
    /// even while the Teams page URL still looks connected.
    pub(crate) fn note_teams_chat_token_failure(&mut self, account_id: &AccountId, message: &str) {
        if message.contains("AADSTS700084") {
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
        if teams_browser_gap_needs_sign_in(message) {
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
        let _ = self.relaunch_teams(account_id, TeamsLaunchMode::Headless, None);
    }

    /// Stop leaves this Account down for the rest of the run.
    pub(crate) fn stop_teams_account(&mut self, account_id: &AccountId) {
        if let Some(teams) = self.teams_runtime.as_mut() {
            teams.stop_session(account_id);
        }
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
            .relaunch_teams(account_id, TeamsLaunchMode::Visible, None)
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
        let _ = self.relaunch_teams(account_id, TeamsLaunchMode::Headless, None);
    }

    /// A Teams meeting shows this Account's one Session on the meeting URL.
    pub(crate) fn show_borrowed_teams_meeting(
        &mut self,
        account_id: &AccountId,
        meeting_url: &str,
    ) -> Result<(), ProviderError> {
        let remembered = steady_window(self.teams_window_mode(account_id));
        self.relaunch_teams(account_id, TeamsLaunchMode::Visible, Some(meeting_url))?;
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
        self.relaunch_teams(account_id, mode, None)?;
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
        self.chat_providers
            .retain(|provider| provider.account_id() != account_id);
        self.call_providers
            .retain(|provider| provider.account_id() != account_id);
        self.presence_providers
            .retain(|provider| provider.account_id() != account_id);
        self.call
            .session_use
            .insert(account_id.clone(), SessionUse::Down);
    }

    /// Settings opens the window on a connected Session and keeps it across a connected probe.
    pub(crate) fn open_teams_window_from_settings(&mut self, account_id: &AccountId) {
        if self
            .relaunch_teams(account_id, TeamsLaunchMode::Visible, None)
            .is_ok()
        {
            self.remember_window(account_id, TeamsWindow::Steady(SteadyTeamsWindow::Settings));
        }
    }

    /// Chats and Calls open the window only when that start control is shown.
    pub(crate) fn open_teams_window_from_chats_or_calls(&mut self, account_id: &AccountId) {
        if !self.chats_and_calls_offer_start_control(account_id) {
            return;
        }
        let _ = self.relaunch_teams(account_id, TeamsLaunchMode::Visible, None);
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
                if self.teams_session_probe.is_none() {
                    self.teams_session_probe = Some(Box::new(CdpSessionProbe));
                }
                self.teams_window.clear();
                self.teams_probe_status.clear();
                self.start_windowless_teams_sessions();
            }
            HubOpenMode::Check | HubOpenMode::Mcp => {}
        }
    }

    /// The interactive Hub tick: a closed window or an exit stays down, then the probe runs.
    pub(crate) fn poll_teams_sessions(&mut self) {
        self.reconcile_teams_processes();
        let accounts: Vec<AccountId> = self.live_ports.keys().cloned().collect();
        for account_id in accounts {
            self.apply_teams_session_probe(&account_id);
        }
    }

    fn start_windowless_teams_sessions(&mut self) {
        if self.teams_runtime.is_none() {
            return;
        }
        let specs = self.teams_session_specs();
        let mut started = Vec::new();
        let mut failed = Vec::new();
        for spec in specs {
            let account_id = spec.account_id.clone();
            match self.relaunch_teams(&account_id, TeamsLaunchMode::Headless, None) {
                Ok(port) => {
                    self.teams_start_errors.remove(&account_id);
                    started.push((account_id, port));
                }
                Err(err) => failed.push((account_id, err.message)),
            }
        }
        let mut tokens = Vec::new();
        if let Some(probe) = self.teams_graph_probe.as_mut() {
            for (account_id, port) in &started {
                if let Some(token) = probe.graph_token(account_id, *port) {
                    tokens.push((account_id.clone(), token));
                }
            }
        }
        for (account_id, message) in failed {
            self.teams_start_errors.insert(account_id, message);
        }
        for (account_id, token) in tokens {
            let _ = install_runtime_graph_token(&mut *self.secrets, &account_id, &token);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
    use xbabel_store::SqliteHubStore;
    use xbabel_teams::session::TeamsSessionManager;

    use super::*;

    fn hub_with_org_and_personal() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        hub.add_teams_account("Privat", TeamsAccountKind::Personal, ContextKind::Personal)
            .expect("personal");
        hub
    }

    fn attach_recording_runtime(
        hub: &mut HubController,
        spawn: RecordingProcessSpawner,
    ) -> tempfile::TempDir {
        let profiles = tempfile::tempdir().expect("profiles");
        let manager = TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(spawn),
            Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);
        profiles
    }

    #[test]
    fn interactive_open_starts_one_windowless_session_per_teams_account() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());

        hub.open_hub(HubOpenMode::Interactive);

        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "one Chromium launch per Teams Account");
        assert!(
            commands.iter().all(|command| {
                command.args.iter().any(|arg| arg == "--headless=new")
                    && command.args.iter().all(|arg| !arg.starts_with("--app="))
            }),
            "each Teams Session starts windowless"
        );
        assert!(commands.iter().any(|command| {
            command
                .args
                .iter()
                .any(|arg| arg == "https://teams.cloud.microsoft/")
        }));
        assert!(commands.iter().any(|command| {
            command
                .args
                .iter()
                .any(|arg| arg == "https://teams.live.com/v2/")
        }));
        for spec in hub.teams_session_specs() {
            assert_eq!(
                hub.session_use(&spec.account_id),
                SessionUse::TeamsClient,
                "Account {} is a running Teams Session",
                spec.account_id.0
            );
        }
    }

    #[test]
    fn a_windowless_start_attaches_library_chat_call_and_presence_not_page_bridge() {
        use xbabel_teams::TeamsAccountKind;

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn);

        hub.open_hub(HubOpenMode::Interactive);

        for spec in hub.teams_session_specs() {
            assert!(
                hub.has_chat_provider(&spec.account_id),
                "a windowless Session attaches the library Chat Provider"
            );
            if spec.kind == TeamsAccountKind::Personal {
                assert!(
                    hub.has_call_provider(&spec.account_id),
                    "Personal Call gate attaches so uncaptured calling fails in the open"
                );
            } else {
                assert!(
                    !hub.has_call_provider(&spec.account_id),
                    "Org Call waits for a real calling transport; no Unconnected stub"
                );
            }
            assert!(
                hub.has_presence_provider(&spec.account_id),
                "a windowless Session attaches the library Presence Provider"
            );
        }

        let personal = hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Personal)
            .expect("personal");
        let personal_presence = hub
            .presence_from_provider(&personal.account_id)
            .expect_err("Personal Presence stays the library gate, not the page bridge");
        assert!(
            personal_presence.kind == xbabel_core::ProviderErrorKind::NotResearched,
            "windowless start must not install the page bridge: {}",
            personal_presence.message
        );

        let org = hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Org)
            .expect("org");
        assert_eq!(
            hub.list_from_chat_provider(&org.account_id)
                .expect("org list"),
            Vec::new(),
            "Org library Chat answers without scraping the Teams page"
        );
    }

    #[test]
    fn library_chat_presence_and_call_survive_live_port_without_page_bridge() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ConversationKind, ConversationSummary, PresenceStatus};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;
        use xbabel_teams::org_presence::TeamsOrgLibraryPresence;
        use xbabel_teams::personal_chat::{
            TeamsPersonalLibraryCall, TeamsPersonalLibraryChat, TeamsPersonalLibraryPresence,
        };
        use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn);

        let specs: Vec<TeamsSessionSpec> = hub.teams_session_specs();
        let org = specs
            .iter()
            .find(|spec| spec.kind == TeamsAccountKind::Org)
            .expect("org account");
        let personal = specs
            .iter()
            .find(|spec| spec.kind == TeamsAccountKind::Personal)
            .expect("personal account");

        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            org.account_id.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org.account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 2,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_presence(TeamsOrgLibraryPresence::connected(
            org.account_id.clone(),
            PresenceStatus::Available,
        ));
        let call_log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.account_id.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&call_log)),
        ));
        hub.attach_personal_library_chat(TeamsPersonalLibraryChat::connected(
            personal.account_id.clone(),
            vec![ConversationSummary {
                id: "19:personal_chat@unq.gbl.spaces".into(),
                account_id: personal.account_id.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Personal Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_personal_library_presence(TeamsPersonalLibraryPresence::new(
            personal.account_id.clone(),
        ));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::new(
            personal.account_id.clone(),
        ));

        hub.note_live_session(org.account_id.clone(), 9333);
        hub.note_live_session(personal.account_id.clone(), 9334);
        hub.refresh_live_inbox();

        let org_list = hub
            .list_from_chat_provider(&org.account_id)
            .expect("Org library Chat must survive a live port");
        assert_eq!(org_list[0].title, "Ada Lovelace");
        assert_eq!(
            hub.presence_from_provider(&org.account_id),
            Ok(PresenceStatus::Available),
            "Org library Presence must survive a live port; page bridge is not a source"
        );
        hub.place_call("19:ada_me@unq.gbl.spaces")
            .expect("Org library Call must still place");
        assert_eq!(
            call_log.borrow().as_slice(),
            &[
                "place:19:ada_me@unq.gbl.spaces".to_string(),
                "refresh_devices".to_string(),
                "list_cameras".to_string(),
                "select_input:default".to_string(),
                "select_output:default".to_string(),
                "select_camera:default".to_string(),
                "set_mic_settings:auto:false".to_string(),
            ]
        );

        let personal_list = hub
            .list_from_chat_provider(&personal.account_id)
            .expect("Personal library Chat must survive a live port");
        assert_eq!(personal_list[0].title, "Personal Ada");
        let personal_presence = hub
            .presence_from_provider(&personal.account_id)
            .expect_err("Personal Presence fails open; page bridge is not a substitute");
        assert!(
            personal_presence.kind == xbabel_core::ProviderErrorKind::NotResearched,
            "unexpected Personal Presence path: {}",
            personal_presence.message
        );
    }

    #[test]
    fn library_chatsvc_and_calling_errors_surface_in_hub_without_page_bridge_fallback() {
        use xbabel_core::{ConversationKind, ConversationSummary, PresenceStatus};
        use xbabel_teams::TeamsAccountKind;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;
        use xbabel_teams::org_presence::TeamsOrgLibraryPresence;

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn);

        let org = hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Org)
            .expect("org account");

        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org.account_id.clone(),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: org.account_id.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 0,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages(
                "19:ada_me@unq.gbl.spaces",
                vec![xbabel_core::ChatLine::plain("1", "Ship the hub")],
                1,
            )
            .with_send_error("chatsvc send down"),
        );
        hub.attach_org_library_presence(TeamsOrgLibraryPresence::connected(
            org.account_id.clone(),
            PresenceStatus::Available,
        ));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.account_id.clone(),
            FakeOrgCallTransport::failing("calling signalling down"),
        ));

        hub.note_live_session(org.account_id.clone(), 9444);
        hub.refresh_live_inbox();
        hub.open_conversation("19:ada_me@unq.gbl.spaces")
            .expect("open");

        let send_err = hub
            .send_conversation_text("19:ada_me@unq.gbl.spaces", "ping")
            .unwrap_err();
        assert_eq!(send_err.message, "chatsvc send down");
        assert_eq!(hub.chat_error(), Some("chatsvc send down"));

        let call_err = hub
            .place_call("19:ada_me@unq.gbl.spaces")
            .expect_err("calling failure must surface; page bridge is not a fallback");
        assert_eq!(call_err.message, "calling signalling down");
        assert_eq!(
            hub.chat_error(),
            Some("calling signalling down"),
            "calling errors appear in the Hub like chatsvc errors"
        );
        assert!(
            hub.call_banner().is_none(),
            "a failed library Call must not invent a CallBanner via the page bridge"
        );
    }

    #[test]
    fn check_open_issues_no_teams_launch() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());

        hub.open_hub(HubOpenMode::Check);

        assert!(
            spawn.commands().is_empty(),
            "--check issues no Teams launch"
        );
        for spec in hub.teams_session_specs() {
            assert_eq!(hub.session_use(&spec.account_id), SessionUse::Down);
        }
    }

    #[test]
    fn mcp_open_issues_no_teams_launch() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());

        hub.open_hub(HubOpenMode::Mcp);

        assert!(spawn.commands().is_empty(), "--mcp issues no Teams launch");
        for spec in hub.teams_session_specs() {
            assert_eq!(hub.session_use(&spec.account_id), SessionUse::Down);
        }
    }

    #[test]
    fn one_account_start_failure_is_status_and_the_other_still_starts() {
        use xbabel_core::{ManagedProcess, ProcessCommand, ProcessSpawner, ProviderError};

        struct FailOrgSpawn {
            inner: RecordingProcessSpawner,
        }

        impl ProcessSpawner for FailOrgSpawn {
            fn chromium_binary(&self) -> Option<String> {
                self.inner.chromium_binary()
            }

            fn spawn(
                &self,
                command: &ProcessCommand,
            ) -> Result<Box<dyn ManagedProcess>, ProviderError> {
                if command.args.iter().any(|arg| arg.contains("teams-org-")) {
                    return Err(ProviderError::new("Profil gesperrt"));
                }
                self.inner.spawn(command)
            }
        }

        let recorded = RecordingProcessSpawner::with_binary("chromium-test");
        let spawn = FailOrgSpawn {
            inner: recorded.clone(),
        };
        let mut hub = hub_with_org_and_personal();
        let profiles = tempfile::tempdir().expect("profiles");
        let manager = TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(spawn),
            Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);

        hub.open_hub(HubOpenMode::Interactive);

        let org = hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Org)
            .expect("org account");
        let personal = hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Personal)
            .expect("personal account");

        assert_eq!(hub.section(), HubSection::Today);
        assert_eq!(
            hub.teams_start_status(&org.account_id).as_deref(),
            Some("Profil gesperrt")
        );
        assert_eq!(hub.session_use(&org.account_id), SessionUse::Down);
        assert!(hub.teams_start_status(&personal.account_id).is_none());
        assert_eq!(
            hub.session_use(&personal.account_id),
            SessionUse::TeamsClient
        );
        let commands = recorded.commands();
        assert_eq!(commands.len(), 1);
        assert!(
            commands[0]
                .args
                .iter()
                .any(|arg| arg == "https://teams.live.com/v2/")
        );
        assert!(commands[0].args.iter().any(|arg| arg == "--headless=new"));
    }

    #[test]
    fn slack_matrix_and_talk_attach_without_chromium() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_slack_account(
            "Slack",
            "T01234567",
            "example-org",
            "U0ABCDEF",
            "xoxp-slack-token",
            ContextKind::Work,
        )
        .expect("slack");
        hub.add_matrix_account(
            "Matrix",
            "https://matrix.example.test",
            "@joe:example.test",
            "XBABELDEV1",
            "syt_matrix_access_token",
            ContextKind::Personal,
        )
        .expect("matrix");
        hub.add_talk_account(
            "Talk",
            "https://cloud.example.test",
            "joe",
            "talk-app-password",
            ContextKind::Personal,
        )
        .expect("talk");

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);

        assert!(
            spawn.commands().is_empty(),
            "Slack, Matrix, and Talk do not launch Chromium"
        );
        let slack = hub.config().slack_accounts[0].account_id.clone();
        let matrix = hub.config().matrix_accounts[0].account_id.clone();
        let talk = hub.config().talk_accounts[0].account_id.clone();
        assert!(hub.has_chat_provider(&slack));
        assert!(hub.has_chat_provider(&matrix));
        assert!(hub.has_chat_provider(&talk));
    }

    #[test]
    fn lifetime_invalid_outlook_sync_renews_the_graph_token_in_the_secret_store() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams");
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.config.calendar_sources.push(CalendarSourceConfig {
            id: "cal-1".into(),
            account_id: account_id.clone(),
            kind: CalendarSourceKind::OutlookTeams,
            context: ContextKind::Work,
            name: "Tresorhaus Berlin Calendar".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: false,
            url: "https://graph.microsoft.com/v1.0/me/calendars/primary".into(),
            username: None,
        });
        hub.secrets_mut()
            .set_secret(
                &xbabel_core::outlook_graph_secret_key(&account_id),
                "stale-graph-token",
            )
            .expect("stale");

        struct FreshGraphProbe;
        impl TeamsGraphProbe for FreshGraphProbe {
            fn graph_token(&mut self, _account_id: &AccountId, _port: u16) -> Option<String> {
                Some("fresh-graph-token".into())
            }
        }
        hub.set_teams_graph_probe(Box::new(FreshGraphProbe));
        hub.live_ports.insert(account_id.clone(), 19_290);

        let renewed = hub.renew_graph_tokens_after_outlook_lifetime_errors(&[SourceSyncError {
            source_id: "cal-1".into(),
            source_name: "Tresorhaus Berlin Calendar".into(),
            message: "Outlook calendarView HTTP 401: {\"error\":{\"code\":\"InvalidAuthenticationToken\",\"message\":\"Invalid token lifetime.\"}}".into(),
        }]);
        assert_eq!(renewed, 1);
        let stored = hub
            .secrets()
            .get_secret(&xbabel_core::outlook_graph_secret_key(&account_id))
            .expect("secret read");
        assert_eq!(stored.as_deref(), Some("fresh-graph-token"));
    }

    #[test]
    fn running_session_stores_graph_token_only_in_the_secret_store() {
        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let db_path = dir.path().join("hub.sqlite");
        let store = SqliteHubStore::open(&db_path).expect("db");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams");
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        struct FixedGraphProbe;
        impl TeamsGraphProbe for FixedGraphProbe {
            fn graph_token(&mut self, _account_id: &AccountId, _port: u16) -> Option<String> {
                Some("graph-live-token".into())
            }
        }
        hub.set_teams_graph_probe(Box::new(FixedGraphProbe));

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);

        let stored = hub
            .secrets()
            .get_secret(&xbabel_core::outlook_graph_secret_key(&account_id))
            .expect("secret read");
        assert_eq!(stored.as_deref(), Some("graph-live-token"));

        let config = std::fs::read_to_string(&cfg_path).expect("config");
        assert!(
            !config.contains("graph-live-token"),
            "Graph token must stay out of config.toml"
        );
        let database = std::fs::read(&db_path).expect("sqlite");
        assert!(
            !database
                .windows(b"graph-live-token".len())
                .any(|window| window == b"graph-live-token"),
            "Graph token must stay out of SQLite"
        );
    }

    struct ScriptedSessionProbe {
        status: TeamsProbeStatus,
    }

    impl TeamsSessionStatusProbe for ScriptedSessionProbe {
        fn status(&mut self, _account_id: &AccountId, _port: u16) -> TeamsProbeStatus {
            self.status
        }
    }

    #[test]
    fn no_fresh_token_without_refresh_refusal_opens_the_sign_in_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        hub.note_teams_chat_token_failure(
            &account_id,
            "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All [teams: page visible, 18 plain / 2 sealed cache entries (2 opened)]",
        );

        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "chat token failure opens the window");
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
            "NoFreshToken without refresh refusal opens the sign-in window"
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
    }

    #[test]
    fn an_expired_spa_refresh_token_keeps_the_sign_in_window_open() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        hub.note_teams_chat_token_failure(
            &account_id,
            "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All (token refresh failed in teams: invalid_grant: AADSTS700084: The refresh token was issued to a single page app (SPA)) [teams: page visible, 18 plain / 2 sealed cache entries (2 opened)]",
        );
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "a connected Teams page must not hide the sign-in window while the SPA refresh token is expired"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
            "AADSTS700084 opens the sign-in window"
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
    }

    #[test]
    fn session_failure_for_an_expired_spa_token_opens_the_sign_in_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
            account_id,
            message: "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All (token refresh failed in teams: invalid_grant: AADSTS700084: The refresh token was issued to a single page app (SPA), and therefore has a fixed, limited lifetime of 1.00:00:00, and cannot be extended. It is now expired and a new sign in request must be sent by the SPA to the sign in page.) [teams: page visible, 19 plain / 0 sealed cache entries (0 opened)]".to_string(),
        });

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "a session failure for an expired SPA refresh token opens the sign-in window"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
            "AADSTS700084 from a session failure opens the sign-in window"
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
    }

    #[test]
    fn session_failure_with_no_teams_tab_opens_the_sign_in_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
            account_id,
            message: "no open Teams or Outlook tab in the browser".to_string(),
        });

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "a missing Teams tab opens the sign-in window"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
            "NoAppTab opens the sign-in window"
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
    }

    #[test]
    fn session_failure_when_the_browser_port_refuses_opens_the_sign_in_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
            account_id,
            message: "no browser on http://127.0.0.1:37825: Connection refused (os error 111)"
                .to_string(),
        });

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "a refused browser port opens the sign-in window"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
            "connection refused opens the sign-in window"
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
    }

    #[test]
    fn a_connected_account_does_not_restart_the_browser_in_a_circle() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
            account_id: account_id.clone(),
            message: "no browser on http://127.0.0.1:37825: Connection refused (os error 111)"
                .to_string(),
        });
        hub.apply_teams_session_probe(&account_id);
        hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
            account_id,
            message: "no open Teams or Outlook tab in the browser".to_string(),
        });

        assert_eq!(
            spawn.commands().len(),
            1,
            "a connected account stays on the running browser"
        );
        assert!(
            spawn.commands()[0]
                .args
                .iter()
                .any(|arg| arg == "--headless=new"),
            "the connected session stays windowless"
        );
    }

    #[test]
    fn a_connected_sign_in_window_is_not_closed_and_reopened() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Loading));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
            account_id: account_id.clone(),
            message: "no open Teams or Outlook tab in the browser".to_string(),
        });
        *status.lock().expect("probe") = TeamsProbeStatus::Connected;
        hub.apply_teams_session_probe(&account_id);
        *status.lock().expect("probe") = TeamsProbeStatus::Loading;
        hub.apply_teams_session_probe(&account_id);
        hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
            account_id,
            message: "no browser on http://127.0.0.1:37825: Connection refused (os error 111)"
                .to_string(),
        });

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "a connected sign-in window stays up instead of closing and opening again"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
            "the sign-in window stays visible"
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
    }

    #[test]
    fn a_recovered_chat_list_closes_the_spa_sign_in_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.note_teams_chat_token_failure(
            &account_id,
            "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All (token refresh failed in teams: invalid_grant: AADSTS700084: SPA)",
        );

        hub.note_teams_chat_list_recovered(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            3,
            "a recovered chat list closes the sign-in window"
        );
        assert!(commands[2].args.iter().any(|arg| arg == "--headless=new"));
    }

    #[test]
    fn the_interactive_poll_opens_a_sign_in_window_when_the_probe_needs_sign_in() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        hub.poll_teams_sessions();

        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "the interactive poll applies the probe");
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
            "NeedsSignIn opens the sign-in window"
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
        assert!(
            hub.chats_and_calls_offer_start_control(&account_id),
            "NeedsSignIn keeps the Chats and Calls start control"
        );
    }

    #[test]
    fn loading_probe_keeps_the_window_closed_and_hides_the_start_control() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Loading,
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            1,
            "a loading probe does not open a sign-in window"
        );
        assert!(
            commands[0].args.iter().any(|arg| arg == "--headless=new")
                && commands[0]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app=")),
            "the running Session stays windowless while the probe is loading"
        );
        assert!(
            !hub.chats_and_calls_offer_start_control(&account_id),
            "Chats and Calls offer no start control while the probe is loading"
        );
    }

    #[test]
    fn needs_sign_in_on_a_running_session_opens_the_sign_in_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "NeedsSignIn opens the sign-in window on the running Session"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
            "the sign-in window is the visible Teams launch"
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn an_open_teams_page_drops_the_missing_tab_line_from_the_group_list() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.cached_conversations.push(ConversationSummary {
            id: "jour-fix".into(),
            account_id: account_id.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::MeetingChat,
            title: "IT Jour Fix".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.set_section(HubSection::Groups);

        hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
            account_id: account_id.clone(),
            message: "no open Teams or Outlook tab in the browser".into(),
        });
        hub.apply_teams_session_probe(&account_id);

        let titles: Vec<String> = hub
            .group_list_rows()
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(titles, vec!["IT Jour Fix".to_string()]);
        assert_eq!(hub.shown_status_error(), None);
        assert_eq!(hub.teams_start_status(&account_id), None);
    }

    struct SettableSessionProbe {
        status: Arc<Mutex<TeamsProbeStatus>>,
    }

    impl TeamsSessionStatusProbe for SettableSessionProbe {
        fn status(&mut self, _account_id: &AccountId, _port: u16) -> TeamsProbeStatus {
            *self.status.lock().expect("probe status")
        }
    }

    #[test]
    fn needs_sign_in_after_the_session_was_connected_opens_the_sign_in_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        assert_eq!(
            spawn.commands().len(),
            1,
            "a connected Session keeps the window closed"
        );

        *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "NeedsSignIn opens the sign-in window after the Session was connected"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
        );
    }

    #[test]
    fn connected_sign_in_window_restarts_the_account_once_without_a_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            3,
            "the connected sign-in window restarts the Account once"
        );
        assert!(
            commands[2].args.iter().any(|arg| arg == "--headless=new")
                && commands[2]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app=")),
            "that restart is without a window"
        );
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn the_same_sign_in_does_not_cycle_the_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.apply_teams_session_probe(&account_id);
        *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
        hub.apply_teams_session_probe(&account_id);
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            3,
            "the same sign-in opens the window once and restarts once"
        );
        assert!(commands[0].args.iter().any(|arg| arg == "--headless=new"));
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
        );
        assert!(
            commands[2].args.iter().any(|arg| arg == "--headless=new")
                && commands[2]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app="))
        );
    }

    #[test]
    fn stop_leaves_the_account_down_for_the_rest_of_the_run() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        hub.stop_teams_account(&account_id);
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.session_use(&account_id),
            SessionUse::Down,
            "Stop leaves the Account down"
        );
        assert!(
            hub.teams_runtime().launch_mode(&account_id).is_none(),
            "Stop closes the Chromium process"
        );
        assert_eq!(
            spawn.commands().len(),
            1,
            "Stop does not start that Account again in this run"
        );
    }

    #[test]
    fn the_interactive_poll_leaves_an_exited_process_down_for_the_run() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        spawn.mark_latest_exited();
        hub.poll_teams_sessions();

        assert_eq!(
            hub.session_use(&account_id),
            SessionUse::Down,
            "an exited process stays down for the run"
        );
        assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
        assert_eq!(
            spawn.commands().len(),
            1,
            "the poll does not start that Account again"
        );
    }

    #[test]
    fn a_process_that_exits_on_its_own_leaves_the_account_down_for_the_rest_of_the_run() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        spawn.mark_latest_exited();
        hub.reconcile_teams_processes();
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.session_use(&account_id),
            SessionUse::Down,
            "an exited process leaves the Account down"
        );
        assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
        assert_eq!(
            spawn.commands().len(),
            1,
            "an exit does not start that Account again in this run"
        );
    }

    #[test]
    fn a_closed_window_leaves_the_account_down_for_the_rest_of_the_run() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        assert!(
            spawn.commands()[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=")),
            "the sign-in window is open before it is closed"
        );

        spawn.mark_latest_exited();
        hub.reconcile_teams_processes();
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.session_use(&account_id),
            SessionUse::Down,
            "closing the window leaves the Account down"
        );
        assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
        assert_eq!(
            spawn.commands().len(),
            2,
            "closing the window does not open another one in this run"
        );
    }

    #[test]
    fn the_next_interactive_open_starts_the_account_without_a_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.stop_teams_account(&account_id);

        hub.open_hub(HubOpenMode::Interactive);

        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "the next Hub open starts the Account");
        assert!(
            commands[1].args.iter().any(|arg| arg == "--headless=new")
                && commands[1]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app=")),
            "that start is without a window"
        );
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn the_hub_does_not_remember_a_switched_off_teams_account() {
        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let before_stop = std::fs::read_to_string(&cfg_path).expect("config");
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.stop_teams_account(&account_id);

        let after_stop = std::fs::read_to_string(&cfg_path).expect("config");
        assert_eq!(
            after_stop, before_stop,
            "Stop does not write a switched-off Teams Account into config"
        );

        let config = xbabel_store::load_config(&cfg_path).expect("reload");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut again = HubController::boot_with_secrets(
            config,
            Some(cfg_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot again");
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let _profiles = attach_recording_runtime(&mut again, spawn.clone());
        again.open_hub(HubOpenMode::Interactive);

        let commands = spawn.commands();
        assert_eq!(commands.len(), 1, "the Account is still configured");
        assert!(
            commands[0].args.iter().any(|arg| arg == "--headless=new")
                && commands[0]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app=")),
            "the next Hub start tries a windowless Session"
        );
        assert_eq!(again.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn chats_and_calls_hide_the_start_control_while_the_session_is_connected() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Connected,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        assert!(
            !hub.chats_and_calls_offer_start_control(&account_id),
            "a connected Session has no Chats or Calls start control"
        );
    }

    #[test]
    fn chats_and_calls_show_the_start_control_when_the_session_is_down() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Connected,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.stop_teams_account(&account_id);

        assert!(
            hub.chats_and_calls_offer_start_control(&account_id),
            "Chats and Calls offer a start control when the Session is down"
        );
    }

    #[test]
    fn chats_and_calls_show_the_start_control_when_the_session_needs_sign_in() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        assert!(
            hub.chats_and_calls_offer_start_control(&account_id),
            "Chats and Calls offer a start control when the Session needs sign-in"
        );
    }

    #[test]
    fn the_chats_and_calls_start_control_opens_the_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.stop_teams_account(&account_id);
        assert!(hub.chats_and_calls_offer_start_control(&account_id));

        hub.open_teams_window_from_chats_or_calls(&account_id);

        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "the start control opens the window");
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn a_settings_window_stays_open_when_the_connected_probe_runs_again() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Connected,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        hub.open_teams_window_from_settings(&account_id);
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "a connected probe does not retract the Settings window"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
        );
        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Visible)
        );
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn a_connected_probe_does_not_retract_a_settings_window_after_sign_in() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.open_teams_window_from_settings(&account_id);

        *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
        hub.apply_teams_session_probe(&account_id);
        *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Visible),
            "a connected probe leaves the Settings window open"
        );
        assert!(
            spawn
                .commands()
                .iter()
                .skip(1)
                .all(|command| command.args.iter().all(|arg| arg != "--headless=new")),
            "the Settings window is not replaced by a windowless Session"
        );
    }

    #[test]
    fn stop_closes_the_settings_window_for_the_rest_of_the_run() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Connected,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.open_teams_window_from_settings(&account_id);
        let launches_while_open = spawn.commands().len();

        hub.stop_teams_account(&account_id);
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(hub.session_use(&account_id), SessionUse::Down);
        assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
        assert_eq!(
            spawn.commands().len(),
            launches_while_open,
            "Stop does not open the Settings window again in this run"
        );
    }

    #[test]
    fn the_next_hub_start_drops_the_settings_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.open_teams_window_from_settings(&account_id);

        hub.open_hub(HubOpenMode::Interactive);

        let commands = spawn.commands();
        assert!(
            commands.last().is_some_and(|command| {
                command.args.iter().any(|arg| arg == "--headless=new")
                    && command.args.iter().all(|arg| !arg.starts_with("--app="))
            }),
            "the next Hub start tries a windowless Session"
        );
        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Headless)
        );

        *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
        hub.apply_teams_session_probe(&account_id);
        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Visible),
            "the next Hub start no longer keeps the Settings window"
        );
    }

    #[test]
    fn stop_ends_the_settings_choice_so_sign_in_can_return_windowless() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.open_teams_window_from_settings(&account_id);
        hub.stop_teams_account(&account_id);
        hub.open_teams_window_from_chats_or_calls(&account_id);

        *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
        hub.apply_teams_session_probe(&account_id);
        *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Headless),
            "Stop ends the Settings window, so sign-in returns to windowless"
        );
    }

    struct ConnectingCall {
        account_id: AccountId,
        state: Option<CallState>,
    }

    impl CallProvider for ConnectingCall {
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

    fn org_account_id(hub: &HubController) -> AccountId {
        hub.teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Org)
            .expect("org account")
            .account_id
    }

    fn personal_account_id(hub: &HubController) -> AccountId {
        hub.teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Personal)
            .expect("personal account")
            .account_id
    }

    fn direct_chat(account_id: AccountId) -> ConversationSummary {
        ConversationSummary {
            id: "ada".into(),
            account_id,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }
    }

    #[test]
    fn a_call_on_the_teams_client_shows_that_accounts_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let org = org_account_id(&hub);
        hub.cached_conversations.push(direct_chat(org.clone()));
        hub.attach_call_provider(Box::new(ConnectingCall {
            account_id: org.clone(),
            state: None,
        }));

        hub.place_call("ada").expect("call");

        assert_eq!(hub.session_use(&org), SessionUse::InCall);
        let latest = spawn.commands().pop().expect("a Call relaunches Chromium");
        assert!(
            latest
                .args
                .iter()
                .any(|arg| arg == "--app=https://teams.cloud.microsoft/"),
            "a Call on the Teams client shows that Account's window"
        );
        assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
    }

    #[test]
    fn hub_owned_call_media_keeps_the_session_windowless() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallScreenShare, CallTile, Participant};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let org = org_account_id(&hub);
        hub.cached_conversations.push(direct_chat(org.clone()));
        let before = spawn.commands().len();
        let ada = Participant {
            id: "ada".into(),
            display_name: "Ada".into(),
            email: None,
        };
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                org.clone(),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_media_fixture(
                vec![CallTile {
                    participant: ada.clone(),
                }],
                Some(CallScreenShare { participant: ada }),
            ),
        );

        hub.place_call("ada").expect("call");

        assert_eq!(hub.session_use(&org), SessionUse::InCall);
        assert!(
            hub.call_media_surface().is_some(),
            "Hub Call surface owns tiles and shared screen"
        );
        assert_eq!(
            spawn.commands().len(),
            before,
            "Hub-owned Call media must not open a second Teams window"
        );
        assert!(!matches!(hub.teams_window_mode(&org), TeamsWindow::Call(_)));
    }

    #[test]
    fn a_call_restores_the_windowless_session_when_it_ends() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let org = org_account_id(&hub);
        hub.cached_conversations.push(direct_chat(org.clone()));
        hub.attach_call_provider(Box::new(ConnectingCall {
            account_id: org.clone(),
            state: None,
        }));
        hub.place_call("ada").expect("call");

        hub.hangup_call(&org).expect("hangup");

        assert_eq!(hub.session_use(&org), SessionUse::TeamsClient);
        let latest = spawn.commands().pop().expect("ending the Call relaunches");
        assert!(
            latest.args.iter().any(|arg| arg == "--headless=new"),
            "ending the Call returns to the windowless Session"
        );
        assert!(
            latest
                .args
                .iter()
                .any(|arg| arg == "https://teams.cloud.microsoft/")
        );
        assert!(latest.args.iter().all(|arg| !arg.starts_with("--app=")));
    }

    #[test]
    fn a_remote_end_restores_the_windowless_session() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let org = org_account_id(&hub);
        hub.cached_conversations.push(direct_chat(org.clone()));
        hub.attach_call_provider(Box::new(ConnectingCall {
            account_id: org.clone(),
            state: None,
        }));
        hub.place_call("ada").expect("call");

        hub.apply_call_event(org.clone(), xbabel_core::CallEvent::State(CallState::Ended));

        let latest = spawn.commands().pop().expect("ending the Call relaunches");
        assert!(
            latest.args.iter().any(|arg| arg == "--headless=new"),
            "a remote end returns to the windowless Session"
        );
    }

    #[test]
    fn a_call_keeps_the_sign_in_window_that_was_in_force() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let org = org_account_id(&hub);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        hub.apply_teams_session_probe(&org);
        hub.cached_conversations.push(direct_chat(org.clone()));
        hub.attach_call_provider(Box::new(ConnectingCall {
            account_id: org.clone(),
            state: None,
        }));
        hub.place_call("ada").expect("call");

        hub.hangup_call(&org).expect("hangup");

        assert_eq!(hub.session_use(&org), SessionUse::TeamsClient);
        let latest = spawn.commands().pop().expect("the Call ends on a launch");
        assert!(
            latest
                .args
                .iter()
                .any(|arg| arg == "--app=https://teams.cloud.microsoft/"),
            "ending the Call keeps the sign-in window"
        );
        assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
    }

    #[test]
    fn a_call_restores_the_settings_window_when_it_ends() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let org = org_account_id(&hub);
        hub.open_teams_window_from_settings(&org);
        hub.cached_conversations.push(direct_chat(org.clone()));
        hub.attach_call_provider(Box::new(ConnectingCall {
            account_id: org.clone(),
            state: None,
        }));
        hub.place_call("ada").expect("call");

        hub.hangup_call(&org).expect("hangup");

        assert_eq!(hub.session_use(&org), SessionUse::TeamsClient);
        let latest = spawn.commands().pop().expect("the Call ends on a launch");
        assert!(
            latest
                .args
                .iter()
                .any(|arg| arg == "--app=https://teams.cloud.microsoft/"),
            "a Settings window stays open after the Call"
        );
        assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
    }

    fn teams_meeting(account_id: AccountId) -> UnifiedEvent {
        UnifiedEvent {
            id: "meet".into(),
            title: "Teams".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![account_id],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/abc".into(),
            }],
            ..UnifiedEvent::default()
        }
    }

    fn user_data_dir(command: &xbabel_core::ProcessCommand) -> Option<&str> {
        command
            .args
            .iter()
            .find_map(|arg| arg.strip_prefix("--user-data-dir="))
    }

    #[test]
    fn a_teams_meeting_shows_the_same_session_on_the_meeting_url() {
        // Personal Teams stays MeetingStage; Org library Call owns Org meetings (ticket 13/14).
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let personal = personal_account_id(&hub);
        let personal_dir = spawn
            .commands()
            .into_iter()
            .find(|command| {
                command
                    .args
                    .iter()
                    .any(|arg| arg == "https://teams.live.com/v2/")
            })
            .and_then(|command| user_data_dir(&command).map(str::to_string))
            .expect("the personal Session already has a profile");
        hub.cached_events.push(teams_meeting(personal.clone()));

        hub.join_event_meeting("meet", 11).expect("borrow");

        assert_eq!(hub.session_use(&personal), SessionUse::BorrowedByMeeting);
        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            3,
            "the meeting restarts that Account's one Chromium"
        );
        let latest = commands.last().expect("meeting launch");
        assert_eq!(user_data_dir(latest), Some(personal_dir.as_str()));
        assert!(
            latest
                .args
                .iter()
                .any(|arg| { arg == "--app=https://teams.microsoft.com/l/meetup-join/abc" }),
            "the same Session is shown on the meeting URL"
        );
        assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
    }

    #[test]
    fn leaving_a_teams_meeting_restores_the_windowless_session() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let personal = personal_account_id(&hub);
        hub.cached_events.push(teams_meeting(personal.clone()));
        hub.join_event_meeting("meet", 11).expect("borrow");

        hub.leave_stage().expect("leave");

        assert!(hub.active_stage().is_none());
        assert_eq!(hub.session_use(&personal), SessionUse::TeamsClient);
        let latest = spawn.commands().pop().expect("leaving relaunches");
        assert!(
            latest.args.iter().any(|arg| arg == "--headless=new"),
            "leaving the MeetingStage returns to the windowless Session"
        );
        assert!(
            latest
                .args
                .iter()
                .any(|arg| arg == "https://teams.live.com/v2/")
        );
        assert!(latest.args.iter().all(|arg| !arg.starts_with("--app=")));
    }

    #[test]
    fn leaving_a_teams_meeting_keeps_the_sign_in_window_that_was_in_force() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let personal = personal_account_id(&hub);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));
        hub.apply_teams_session_probe(&personal);
        hub.cached_events.push(teams_meeting(personal.clone()));
        hub.join_event_meeting("meet", 11).expect("borrow");

        hub.leave_stage().expect("leave");

        assert_eq!(hub.session_use(&personal), SessionUse::TeamsClient);
        let latest = spawn.commands().pop().expect("leaving relaunches");
        assert!(
            latest
                .args
                .iter()
                .any(|arg| arg == "--app=https://teams.live.com/v2/"),
            "leaving keeps the sign-in window"
        );
        assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
        assert!(latest.args.iter().all(|arg| !arg.contains("meetup-join")));
    }

    #[test]
    fn leaving_a_teams_meeting_restores_the_settings_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let personal = personal_account_id(&hub);
        hub.open_teams_window_from_settings(&personal);
        hub.cached_events.push(teams_meeting(personal.clone()));
        hub.join_event_meeting("meet", 11).expect("borrow");

        hub.leave_stage().expect("leave");

        assert_eq!(hub.session_use(&personal), SessionUse::TeamsClient);
        let latest = spawn.commands().pop().expect("leaving relaunches");
        assert!(
            latest
                .args
                .iter()
                .any(|arg| arg == "--app=https://teams.live.com/v2/"),
            "leaving restores the Settings window"
        );
        assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
        assert!(latest.args.iter().all(|arg| !arg.contains("meetup-join")));
    }

    #[test]
    fn answering_a_call_during_a_borrowed_meeting_stage_leaves_that_stage() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let personal = personal_account_id(&hub);
        hub.cached_events.push(teams_meeting(personal.clone()));
        hub.join_event_meeting("meet", 11).expect("borrow");
        let launches_while_borrowed = spawn.commands().len();
        hub.attach_call_provider(Box::new(ConnectingCall {
            account_id: personal.clone(),
            state: None,
        }));

        hub.answer_call(&personal).expect("answer");

        assert_eq!(hub.session_use(&personal), SessionUse::BorrowedByMeeting);
        assert_eq!(
            hub.active_stage().map(|stage| stage.event_id.as_str()),
            Some("meet")
        );
        assert_eq!(
            spawn.commands().len(),
            launches_while_borrowed,
            "answering does not restart Chromium onto the Teams client"
        );
        let latest = spawn.commands().pop().expect("meeting launch");
        assert!(
            latest
                .args
                .iter()
                .any(|arg| arg == "--app=https://teams.microsoft.com/l/meetup-join/abc"),
            "the MeetingStage stays on the meeting URL"
        );
    }

    #[test]
    fn hanging_up_a_call_during_a_borrowed_meeting_stage_leaves_that_stage() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let personal = personal_account_id(&hub);
        hub.cached_events.push(teams_meeting(personal.clone()));
        hub.join_event_meeting("meet", 11).expect("borrow");
        let launches_while_borrowed = spawn.commands().len();
        hub.attach_call_provider(Box::new(ConnectingCall {
            account_id: personal.clone(),
            state: None,
        }));
        hub.answer_call(&personal).expect("answer");

        hub.hangup_call(&personal).expect("hangup");

        assert_eq!(hub.session_use(&personal), SessionUse::BorrowedByMeeting);
        assert_eq!(
            hub.active_stage().map(|stage| stage.event_id.as_str()),
            Some("meet")
        );
        assert_eq!(
            spawn.commands().len(),
            launches_while_borrowed,
            "hanging up does not restart Chromium onto the Teams client"
        );
    }

    #[test]
    fn an_incoming_call_during_a_borrowed_meeting_stage_stays_on_that_stage() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let personal = personal_account_id(&hub);
        hub.cached_events.push(teams_meeting(personal.clone()));
        hub.join_event_meeting("meet", 11).expect("borrow");
        let launches_while_borrowed = spawn.commands().len();

        hub.receive_incoming_call(&personal, 12);

        assert_eq!(hub.session_use(&personal), SessionUse::BorrowedByMeeting);
        assert!(hub.incoming_call_on_meeting_stage());
        assert!(hub.call_banner().is_none());
        assert_eq!(
            hub.active_stage().map(|stage| stage.event_id.as_str()),
            Some("meet")
        );
        assert_eq!(
            spawn.commands().len(),
            launches_while_borrowed,
            "an incoming Call does not replace the MeetingStage"
        );
        let latest = spawn.commands().pop().expect("meeting launch");
        assert!(
            latest
                .args
                .iter()
                .any(|arg| { arg == "--app=https://teams.microsoft.com/l/meetup-join/abc" })
        );
    }

    #[test]
    fn the_other_account_keeps_its_session_through_a_call_and_a_meeting_stage() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let org = org_account_id(&hub);
        let personal = hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Personal)
            .expect("personal account")
            .account_id;
        let personal_before: Vec<_> = spawn
            .commands()
            .into_iter()
            .filter(|command| {
                command
                    .args
                    .iter()
                    .any(|arg| arg.contains("teams.live.com"))
            })
            .collect();
        let personal_port = hub.live_ports.get(&personal).copied();
        hub.cached_conversations.push(direct_chat(org.clone()));
        hub.attach_call_provider(Box::new(ConnectingCall {
            account_id: org.clone(),
            state: None,
        }));

        hub.place_call("ada").expect("call");
        hub.hangup_call(&org).expect("hangup");
        hub.cached_events.push(teams_meeting(org.clone()));
        hub.join_event_meeting("meet", 11).expect("borrow");
        hub.leave_stage().expect("leave");

        let personal_after: Vec<_> = spawn
            .commands()
            .into_iter()
            .filter(|command| {
                command
                    .args
                    .iter()
                    .any(|arg| arg.contains("teams.live.com"))
            })
            .collect();
        assert_eq!(
            personal_after, personal_before,
            "the other Account keeps the same Session"
        );
        assert_eq!(hub.live_ports.get(&personal).copied(), personal_port);
        assert_eq!(hub.session_use(&personal), SessionUse::TeamsClient);
    }

    #[test]
    fn attaching_live_org_and_personal_sessions_brings_both_online_concurrently() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use xbabel_teams::teams_engine::session::{
            App, BoxFuture, Diagnosis, OpenedTab, Result as SessionResult, TabChannel, Transport,
        };

        struct FakeSessionTransport {
            checks: Arc<AtomicUsize>,
        }

        impl Transport for FakeSessionTransport {
            fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
                self.checks.fetch_add(1, Ordering::SeqCst);
                Box::pin(async { Ok(()) })
            }

            fn open(
                &self,
                _app: App,
                _with_events: bool,
            ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
                let mut channel = TabChannel::new(false);
                tokio::spawn(async move {
                    while let Some(cmd) = channel.commands.recv().await {
                        let answer = if cmd.method == "Storage.getCookies" {
                            Ok(serde_json::json!({
                                "cookies": [{
                                    "name": "msal.cache.encryption",
                                    "value": "{\"id\":\"k\",\"key\":\"s\"}",
                                    "domain": "teams.cloud.microsoft",
                                    "path": "/",
                                    "expires": -1,
                                    "httpOnly": false,
                                    "secure": true,
                                    "sameSite": "None",
                                    "priority": "Medium",
                                    "sourceScheme": "Secure",
                                    "sourcePort": 443
                                }]
                            }))
                        } else {
                            Ok(serde_json::json!({}))
                        };
                        cmd.respond(answer);
                    }
                });
                Box::pin(async move { Ok(Some((channel.control, channel.events))) })
            }

            fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
                Box::pin(async { Ok(()) })
            }

            fn diagnose(&self) -> BoxFuture<'_, SessionResult<Diagnosis>> {
                Box::pin(async { Ok(Diagnosis::default()) })
            }
        }

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        let checks = Arc::new(AtomicUsize::new(0));
        let checks_ref = Arc::clone(&checks);
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let bridge = TokioLiveTeamsBridge::with_connector(
            runtime.handle().clone(),
            tx,
            Arc::new(move |spec, _port| {
                let checks = Arc::clone(&checks_ref);
                Box::pin(async move {
                    let t: Arc<dyn Transport> = Arc::new(FakeSessionTransport { checks });
                    match spec.kind {
                        TeamsAccountKind::Org => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                                spec.account_id,
                                Arc::clone(&t),
                                t,
                            )
                            .await
                        }
                        TeamsAccountKind::Personal => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                                spec.account_id,
                                t,
                            )
                            .await
                        }
                    }
                })
            }),
        );
        hub.attach_live_teams_bridge(Box::new(bridge), rx);

        hub.open_hub(HubOpenMode::Interactive);

        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let mut applied = 0usize;
        while applied < 2 && std::time::Instant::now() < deadline {
            applied += hub.pump_live_teams_events();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            applied, 2,
            "both Org and Personal attach events should arrive"
        );

        let org = org_account_id(&hub);
        let personal = personal_account_id(&hub);
        assert_eq!(
            hub.chat_provider_health(&org),
            Some(SessionHealth::Connected)
        );
        assert_eq!(
            hub.chat_provider_health(&personal),
            Some(SessionHealth::Connected)
        );
        assert!(hub.teams_msal_persisted(&org));
        assert_eq!(
            checks.load(Ordering::SeqCst),
            3,
            "2 Org + 1 Personal handles"
        );
        assert_eq!(spawn.commands().len(), 2, "neither Account restarted");
    }

    #[test]
    fn context_filter_switches_between_all_work_and_personal_without_restarting_live_sessions() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);

        let org = org_account_id(&hub);
        let personal = personal_account_id(&hub);
        let org_port = hub.live_ports.get(&org).copied();
        let personal_port = hub.live_ports.get(&personal).copied();
        let launches_before = spawn.commands().len();

        hub.apply_live_teams_event(LiveTeamsEvent::SessionConnected {
            account_id: org.clone(),
            kind: TeamsAccountKind::Org,
            port: org_port.expect("org port"),
            msal_persisted: true,
        });
        hub.apply_live_teams_event(LiveTeamsEvent::SessionConnected {
            account_id: personal.clone(),
            kind: TeamsAccountKind::Personal,
            port: personal_port.expect("personal port"),
            msal_persisted: false,
        });
        hub.apply_org_library_chat(TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:org_chat@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Work Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.apply_personal_library_chat(TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![ConversationSummary {
                id: "19:personal_chat@unq.gbl.spaces".into(),
                account_id: personal.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Personal Grace".into(),
                unread_count: 0,
                latest_line: "hey".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.refresh_live_inbox();

        hub.set_context_filter(ContextFilter::Work);
        let work_titles: Vec<&str> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(work_titles, vec!["Work Ada"]);
        assert_eq!(
            hub.chat_provider_health(&org),
            Some(SessionHealth::Connected)
        );
        assert_eq!(
            hub.chat_provider_health(&personal),
            Some(SessionHealth::Connected)
        );

        hub.set_context_filter(ContextFilter::Personal);
        let personal_titles: Vec<&str> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(personal_titles, vec!["Personal Grace"]);
        assert_eq!(
            hub.chat_provider_health(&org),
            Some(SessionHealth::Connected)
        );
        assert_eq!(
            hub.chat_provider_health(&personal),
            Some(SessionHealth::Connected)
        );

        hub.set_context_filter(ContextFilter::All);
        assert_eq!(hub.visible_conversations().len(), 2);
        assert_eq!(hub.live_ports.get(&org).copied(), org_port);
        assert_eq!(hub.live_ports.get(&personal).copied(), personal_port);
        assert_eq!(spawn.commands().len(), launches_before);
    }

    #[test]
    fn live_session_failure_surfaces_in_hub_without_wiping_cached_conversations_or_page_bridge() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::teams_engine::session::{
            App, BoxFuture, Diagnosis, Error as SessionError, OpenedTab, Result as SessionResult,
            Transport,
        };

        struct FailingTransport;
        impl Transport for FailingTransport {
            fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
                Box::pin(async { Err(SessionError::Cdp("cdp socket closed".into())) })
            }
            fn open(
                &self,
                _app: App,
                _with_events: bool,
            ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
                Box::pin(async { Ok(None) })
            }
            fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
                Box::pin(async { Ok(()) })
            }
            fn diagnose(&self) -> BoxFuture<'_, SessionResult<Diagnosis>> {
                Box::pin(async { Ok(Diagnosis::default()) })
            }
        }

        struct OkTransport;
        impl Transport for OkTransport {
            fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
                Box::pin(async { Ok(()) })
            }
            fn open(
                &self,
                _app: App,
                _with_events: bool,
            ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
                Box::pin(async { Ok(None) })
            }
            fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
                Box::pin(async { Ok(()) })
            }
            fn diagnose(&self) -> BoxFuture<'_, SessionResult<Diagnosis>> {
                Box::pin(async { Ok(Diagnosis::default()) })
            }
        }

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        let org = org_account_id(&hub);
        let personal = personal_account_id(&hub);
        hub.cached_conversations.push(ConversationSummary {
            id: "19:cached_org@unq.gbl.spaces".into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Cached Ada".into(),
            unread_count: 1,
            latest_line: "prior message".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "19:cached_personal@unq.gbl.spaces".into(),
            account_id: personal.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Cached Grace".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });

        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let bridge = TokioLiveTeamsBridge::with_connector(
            runtime.handle().clone(),
            tx,
            Arc::new(move |spec, _port| {
                Box::pin(async move {
                    match spec.kind {
                        TeamsAccountKind::Org => {
                            let t: Arc<dyn Transport> = Arc::new(FailingTransport);
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                                spec.account_id,
                                Arc::clone(&t),
                                t,
                            )
                            .await
                        }
                        TeamsAccountKind::Personal => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                                spec.account_id,
                                Arc::new(OkTransport),
                            )
                            .await
                        }
                    }
                })
            }),
        );
        hub.attach_live_teams_bridge(Box::new(bridge), rx);
        hub.open_hub(HubOpenMode::Interactive);

        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let mut applied = 0usize;
        while applied < 2 && std::time::Instant::now() < deadline {
            applied += hub.pump_live_teams_events();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(applied, 2);

        hub.refresh_live_inbox();

        assert!(
            hub.chat_error()
                .is_some_and(|err| err.contains("cdp socket closed")),
            "live transport error must stay visible across inbox refresh: {:?}",
            hub.chat_error()
        );
        assert!(
            hub.teams_start_status(&org)
                .is_some_and(|err| err.contains("cdp socket closed"))
        );
        assert_eq!(hub.chat_provider_health(&org), Some(SessionHealth::Offline));
        assert_eq!(
            hub.chat_provider_health(&personal),
            Some(SessionHealth::Connected)
        );
        let titles: Vec<&str> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Cached Ada", "Cached Grace"]);
    }

    #[test]
    fn live_teams_bridge_attaches_org_call_engine_and_pumps_call_events() {
        use std::sync::Arc;
        use std::sync::atomic::AtomicUsize;
        use xbabel_core::{CallCommand, CallEvent, ConversationKind, ConversationSummary};
        use xbabel_teams::teams_engine::session::{
            App, BoxFuture, Diagnosis, OpenedTab, Result as SessionResult, Transport,
        };

        struct OkTransport;
        impl Transport for OkTransport {
            fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
                Box::pin(async { Ok(()) })
            }
            fn open(
                &self,
                _app: App,
                _with_events: bool,
            ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
                Box::pin(async { Ok(None) })
            }
            fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
                Box::pin(async { Ok(()) })
            }
            fn diagnose(&self) -> BoxFuture<'_, SessionResult<Diagnosis>> {
                Box::pin(async { Ok(Diagnosis::default()) })
            }
        }

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        let org = org_account_id(&hub);
        hub.cached_conversations.push(ConversationSummary {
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
        });

        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let started_engines = Arc::new(AtomicUsize::new(0));
        let started_ref = Arc::clone(&started_engines);
        let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel::<CallCommand>();
        let (call_ev_tx, call_ev_rx) = tokio::sync::mpsc::unbounded_channel::<CallEvent>();
        let cmd_tx_holder = Arc::new(std::sync::Mutex::new(Some((cmd_tx, call_ev_rx))));

        let bridge = TokioLiveTeamsBridge::with_connector(
            runtime.handle().clone(),
            tx,
            Arc::new(move |spec, _port| {
                Box::pin(async move {
                    let t: Arc<dyn Transport> = Arc::new(OkTransport);
                    match spec.kind {
                        TeamsAccountKind::Org => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                                spec.account_id,
                                Arc::clone(&t),
                                t,
                            )
                            .await
                        }
                        TeamsAccountKind::Personal => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                                spec.account_id,
                                t,
                            )
                            .await
                        }
                    }
                })
            }),
        )
        .with_call_starter(Arc::new(move |_lib_session| {
            let started = Arc::clone(&started_ref);
            let holder = Arc::clone(&cmd_tx_holder);
            Box::pin(async move {
                started.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(holder.lock().unwrap().take().expect("call bridge pair"))
            })
        }));

        hub.attach_live_teams_bridge(Box::new(bridge), rx);
        hub.open_hub(HubOpenMode::Interactive);

        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while !hub.has_call_provider(&org) && std::time::Instant::now() < deadline {
            hub.pump_live_teams_events();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(started_engines.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert!(hub.has_call_provider(&org));

        hub.place_call("19:ada_me@unq.gbl.spaces")
            .expect("dial via attached live call provider");
        assert!(matches!(
            cmd_rx.try_recv().expect("forwarded Dial"),
            CallCommand::Dial { .. }
        ));

        call_ev_tx
            .send(CallEvent::State(CallState::Connected))
            .unwrap();
        call_ev_tx.send(CallEvent::Muted(true)).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while !hub.is_call_muted() && std::time::Instant::now() < deadline {
            hub.pump_live_teams_events();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(hub.is_call_muted());
        assert_eq!(
            hub.call_banner().map(|b| b.state),
            Some(CallState::Connected)
        );
    }

    struct PersonalPageFetchFakeTransport {
        evals: Arc<std::sync::Mutex<Vec<String>>>,
    }

    impl xbabel_teams::teams_engine::session::Transport for PersonalPageFetchFakeTransport {
        fn check(
            &self,
        ) -> xbabel_teams::teams_engine::session::BoxFuture<
            '_,
            xbabel_teams::teams_engine::session::Result<()>,
        > {
            Box::pin(async { Ok(()) })
        }

        fn open(
            &self,
            _app: xbabel_teams::teams_engine::session::App,
            _with_events: bool,
        ) -> xbabel_teams::teams_engine::session::BoxFuture<
            '_,
            xbabel_teams::teams_engine::session::Result<
                Option<xbabel_teams::teams_engine::session::OpenedTab>,
            >,
        > {
            let evals = Arc::clone(&self.evals);
            Box::pin(async move {
                let mut channel = xbabel_teams::teams_engine::session::TabChannel::new(false);
                tokio::spawn(async move {
                    while let Some(cmd) = channel.commands.recv().await {
                        let expr = cmd
                            .params
                            .get("expression")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        if cmd.method == "Runtime.evaluate" {
                            evals.lock().unwrap().push(expr.clone());
                            let body = if expr.contains("teams.live.com/api/csa/") {
                                serde_json::json!({
                                    "chats": [{
                                        "id": "19:mia_me@unq.gbl.spaces",
                                        "isOneOnOne": true,
                                        "title": "",
                                        "lastMessage": {
                                            "content": "Hoi Joe!",
                                            "imdisplayname": "Mia Keller"
                                        },
                                        "members": [{
                                            "mri": "8:live:mia-id",
                                            "friendlyName": "Mia Keller"
                                        }]
                                    }],
                                    "metadata": { "syncToken": "tok" }
                                })
                            } else if expr.contains("teams.live.com/api/mt/beta/users/searchUsers")
                            {
                                serde_json::json!({
                                    "mia@example.test": {
                                        "status": "Success",
                                        "userProfiles": [{
                                            "mri": "8:live:mia-id",
                                            "displayName": "Mia Keller",
                                            "email": "mia@example.test",
                                            "type": "SkypeConsumer"
                                        }]
                                    }
                                })
                            } else if expr.contains("/messages")
                                && expr.contains("\"method\":\"POST\"")
                            {
                                serde_json::json!({ "OriginalArrivalTime": "9001" })
                            } else if expr.contains("/messages") {
                                serde_json::json!({
                                    "messages": [{
                                        "id": "5001",
                                        "content": "<p>Hoi Joe!</p>",
                                        "messagetype": "RichText/Html",
                                        "imdisplayname": "Mia Keller"
                                    }]
                                })
                            } else {
                                serde_json::json!({})
                            };
                            cmd.respond(Ok(serde_json::json!({
                                "result": {
                                    "value": {
                                        "status": 200,
                                        "body": body
                                    }
                                }
                            })));
                        } else {
                            cmd.respond(Ok(serde_json::json!({})));
                        }
                    }
                });
                Ok(Some((channel.control, channel.events)))
            })
        }

        fn wake(
            &self,
            _app: xbabel_teams::teams_engine::session::App,
        ) -> xbabel_teams::teams_engine::session::BoxFuture<
            '_,
            xbabel_teams::teams_engine::session::Result<()>,
        > {
            Box::pin(async { Ok(()) })
        }

        fn diagnose(
            &self,
        ) -> xbabel_teams::teams_engine::session::BoxFuture<
            '_,
            xbabel_teams::teams_engine::session::Result<
                xbabel_teams::teams_engine::session::Diagnosis,
            >,
        > {
            Box::pin(async { Ok(xbabel_teams::teams_engine::session::Diagnosis::default()) })
        }
    }

    #[test]
    fn live_personal_session_wires_page_fetch_chat_provider_in_hub() {
        use std::sync::{Arc, Mutex};
        use xbabel_teams::teams_engine::session::Transport;

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        let evals = Arc::new(Mutex::new(Vec::new()));
        let evals_ref = Arc::clone(&evals);
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let bridge = TokioLiveTeamsBridge::with_connector(
            runtime.handle().clone(),
            tx,
            Arc::new(move |spec, _port| {
                let evals = Arc::clone(&evals_ref);
                Box::pin(async move {
                    let t: Arc<dyn Transport> = Arc::new(PersonalPageFetchFakeTransport { evals });
                    match spec.kind {
                        TeamsAccountKind::Org => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                                spec.account_id,
                                Arc::clone(&t),
                                t,
                            )
                            .await
                        }
                        TeamsAccountKind::Personal => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                                spec.account_id,
                                t,
                            )
                            .await
                        }
                    }
                })
            }),
        )
        .with_live_chat_sessions();
        hub.attach_live_teams_bridge(Box::new(bridge), rx);
        hub.open_hub(HubOpenMode::Interactive);

        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let mut applied = 0usize;
        while applied < 2 && std::time::Instant::now() < deadline {
            applied += hub.pump_live_teams_events();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(applied, 2);

        let personal = personal_account_id(&hub);
        hub.refresh_live_inbox();
        assert!(
            hub.visible_conversations()
                .iter()
                .any(|c| c.id == "19:mia_me@unq.gbl.spaces" && c.title == "Mia Keller"),
            "Personal live page-fetch must populate visible Conversations"
        );

        let hits = hub
            .search_directory_people(&personal, "mia@example.test")
            .expect("Personal live page-fetch directory search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].directory_person.display_name, "Mia Keller");
    }

    struct UngrantedOrgTransport;

    impl xbabel_teams::teams_engine::session::Transport for UngrantedOrgTransport {
        fn check(
            &self,
        ) -> xbabel_teams::teams_engine::session::BoxFuture<
            '_,
            xbabel_teams::teams_engine::session::Result<()>,
        > {
            Box::pin(async { Ok(()) })
        }

        fn open(
            &self,
            _app: xbabel_teams::teams_engine::session::App,
            _with_events: bool,
        ) -> xbabel_teams::teams_engine::session::BoxFuture<
            '_,
            xbabel_teams::teams_engine::session::Result<
                Option<xbabel_teams::teams_engine::session::OpenedTab>,
            >,
        > {
            Box::pin(async move {
                let mut channel = xbabel_teams::teams_engine::session::TabChannel::new(false);
                tokio::spawn(async move {
                    while let Some(cmd) = channel.commands.recv().await {
                        cmd.respond(Ok(serde_json::json!({
                            "result": { "value": {
                                "noToken": true,
                                "refreshError": "the app is not granted the scope"
                            }}
                        })));
                    }
                });
                Ok(Some((channel.control, channel.events)))
            })
        }

        fn wake(
            &self,
            _app: xbabel_teams::teams_engine::session::App,
        ) -> xbabel_teams::teams_engine::session::BoxFuture<
            '_,
            xbabel_teams::teams_engine::session::Result<()>,
        > {
            Box::pin(async { Ok(()) })
        }

        fn diagnose(
            &self,
        ) -> xbabel_teams::teams_engine::session::BoxFuture<
            '_,
            xbabel_teams::teams_engine::session::Result<
                xbabel_teams::teams_engine::session::Diagnosis,
            >,
        > {
            Box::pin(async { Ok(xbabel_teams::teams_engine::session::Diagnosis::default()) })
        }
    }

    #[test]
    fn live_org_session_shows_an_error_when_its_identity_cannot_be_resolved() {
        use std::sync::{Arc, Mutex};
        use xbabel_teams::teams_engine::session::Transport;

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        let evals = Arc::new(Mutex::new(Vec::new()));
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let bridge = TokioLiveTeamsBridge::with_connector(
            runtime.handle().clone(),
            tx,
            Arc::new(move |spec, _port| {
                let evals = Arc::clone(&evals);
                Box::pin(async move {
                    match spec.kind {
                        TeamsAccountKind::Org => {
                            let t: Arc<dyn Transport> = Arc::new(UngrantedOrgTransport);
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                                spec.account_id,
                                Arc::clone(&t),
                                t,
                            )
                            .await
                        }
                        TeamsAccountKind::Personal => {
                            let t: Arc<dyn Transport> =
                                Arc::new(PersonalPageFetchFakeTransport { evals });
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                                spec.account_id,
                                t,
                            )
                            .await
                        }
                    }
                })
            }),
        )
        .with_live_chat_sessions();
        hub.attach_live_teams_bridge(Box::new(bridge), rx);
        hub.open_hub(HubOpenMode::Interactive);

        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while hub.chat_error().is_none() && std::time::Instant::now() < deadline {
            hub.pump_live_teams_events();
            std::thread::sleep(Duration::from_millis(5));
        }

        assert!(hub.chat_error().is_some());
    }

    #[test]
    fn live_personal_session_place_shows_the_trap_error_without_dialing() {
        use std::sync::{Arc, Mutex};
        use xbabel_core::CallStartMedia;
        use xbabel_teams::teams_engine::session::Transport;

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        let evals = Arc::new(Mutex::new(Vec::new()));
        let evals_ref = Arc::clone(&evals);
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let bridge = TokioLiveTeamsBridge::with_connector(
            runtime.handle().clone(),
            tx,
            Arc::new(move |spec, _port| {
                let evals = Arc::clone(&evals_ref);
                Box::pin(async move {
                    let t: Arc<dyn Transport> = Arc::new(PersonalPageFetchFakeTransport { evals });
                    match spec.kind {
                        TeamsAccountKind::Org => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                                spec.account_id,
                                Arc::clone(&t),
                                t,
                            )
                            .await
                        }
                        TeamsAccountKind::Personal => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                                spec.account_id,
                                t,
                            )
                            .await
                        }
                    }
                })
            }),
        )
        .with_live_chat_sessions();
        hub.attach_live_teams_bridge(Box::new(bridge), rx);
        hub.open_hub(HubOpenMode::Interactive);

        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let mut applied = 0usize;
        while applied < 2 && std::time::Instant::now() < deadline {
            applied += hub.pump_live_teams_events();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(applied, 2);

        let personal = personal_account_id(&hub);
        let hits = hub
            .search_directory_people(&personal, "mia@example.test")
            .expect("Personal directory search");
        let err = hub
            .call_directory_person(&hits[0].directory_person, CallStartMedia::Audio)
            .expect_err("an empty trap body is not Dialing");
        assert!(
            err.message.contains("trap/tokens"),
            "the Hub must show the page error, got {}",
            err.message
        );
        assert!(hub.call_banner().is_none());
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn opening_and_sending_personal_conversation_uses_live_page_fetch() {
        use std::sync::{Arc, Mutex};
        use xbabel_teams::teams_engine::session::Transport;

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        let evals = Arc::new(Mutex::new(Vec::new()));
        let evals_ref = Arc::clone(&evals);
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let bridge = TokioLiveTeamsBridge::with_connector(
            runtime.handle().clone(),
            tx,
            Arc::new(move |spec, _port| {
                let evals = Arc::clone(&evals_ref);
                Box::pin(async move {
                    let t: Arc<dyn Transport> = Arc::new(PersonalPageFetchFakeTransport { evals });
                    match spec.kind {
                        TeamsAccountKind::Org => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                                spec.account_id,
                                Arc::clone(&t),
                                t,
                            )
                            .await
                        }
                        TeamsAccountKind::Personal => {
                            xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                                spec.account_id,
                                t,
                            )
                            .await
                        }
                    }
                })
            }),
        )
        .with_live_chat_sessions();
        hub.attach_live_teams_bridge(Box::new(bridge), rx);
        hub.open_hub(HubOpenMode::Interactive);

        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let mut applied = 0usize;
        while applied < 2 && std::time::Instant::now() < deadline {
            applied += hub.pump_live_teams_events();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(applied, 2);

        hub.refresh_live_inbox();
        hub.open_conversation("19:mia_me@unq.gbl.spaces").expect(
            "opening Personal Conversation must load history despite unresearched read_receipts",
        );
        let thread = hub.open_thread().expect("open Personal thread");
        assert_eq!(thread.lines.len(), 1);
        assert_eq!(thread.lines[0].body, "Hoi Joe!");

        hub.send_conversation_text("19:mia_me@unq.gbl.spaces", "Bis bald!")
            .expect("sending Personal text must execute live page-fetch");
        assert!(
            evals
                .lock()
                .unwrap()
                .iter()
                .any(|expr| expr.contains("/messages") && expr.contains("\"method\":\"POST\"")),
            "Personal send must POST to teams.live.com via page-fetch"
        );
    }
}
