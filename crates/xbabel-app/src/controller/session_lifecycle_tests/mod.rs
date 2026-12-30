use super::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
use xbabel_store::SqliteHubStore;
use xbabel_teams::session::TeamsSessionManager;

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

impl HubController {
    pub(crate) fn set_teams_session_probe(&mut self, probe: Box<dyn TeamsSessionStatusProbe>) {
        self.teams_session_probe = Some(probe);
    }

    /// Hands the window rules the status the test probe answers, as a finished background
    /// probe of the 15-second round does.
    pub(crate) fn apply_teams_session_probe(&mut self, account_id: &AccountId) {
        let Some(port) = self.live_ports.get(account_id).copied() else {
            return;
        };
        let Some(probe) = self.teams_session_probe.as_mut() else {
            return;
        };
        let status = probe.status(account_id, port);
        self.apply_teams_probe_status(account_id, status);
    }
}

struct ScriptedSessionProbe {
    status: TeamsProbeStatus,
}

impl TeamsSessionStatusProbe for ScriptedSessionProbe {
    fn status(&mut self, _account_id: &AccountId, _port: u16) -> TeamsProbeStatus {
        self.status
    }
}

struct SettableSessionProbe {
    status: Arc<Mutex<TeamsProbeStatus>>,
}

impl TeamsSessionStatusProbe for SettableSessionProbe {
    fn status(&mut self, _account_id: &AccountId, _port: u16) -> TeamsProbeStatus {
        *self.status.lock().expect("probe status")
    }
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
                        } else if expr.contains("teams.live.com/api/mt/beta/users/searchUsers") {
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
                        } else if expr.contains("/messages") && expr.contains("\"method\":\"POST\"")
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
        _: &'static [xbabel_teams::teams_engine::session::App],
    ) -> xbabel_teams::teams_engine::session::BoxFuture<
        '_,
        xbabel_teams::teams_engine::session::Result<xbabel_teams::teams_engine::session::Diagnosis>,
    > {
        Box::pin(async { Ok(xbabel_teams::teams_engine::session::Diagnosis::default()) })
    }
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
        _: &'static [xbabel_teams::teams_engine::session::App],
    ) -> xbabel_teams::teams_engine::session::BoxFuture<
        '_,
        xbabel_teams::teams_engine::session::Result<xbabel_teams::teams_engine::session::Diagnosis>,
    > {
        Box::pin(async { Ok(xbabel_teams::teams_engine::session::Diagnosis::default()) })
    }
}

mod personal_call_engine;
mod session;
mod session_2;
mod session_3;
