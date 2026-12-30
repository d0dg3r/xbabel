//! Dual Org + Personal library Sessions without a browser or tokens on disk.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use serde_json::{Value, json};
use session::{
    App, BoxFuture, Diagnosis, IC3, OpenedTab, Request, Result as SessionResult, Scope, TabChannel,
    Transport,
};
use xbabel_core::AccountId;
use xbabel_teams::{
    TeamsAccountKind,
    library_sessions::{TeamsLibrarySession, TeamsLibrarySessions},
};

struct FakeTransport {
    checks: Arc<AtomicUsize>,
    opened_apps: Arc<Mutex<Vec<App>>>,
    tab_responder: Option<Arc<dyn Fn(App) -> OpenedTab + Send + Sync>>,
}

impl FakeTransport {
    fn new() -> Self {
        Self {
            checks: Arc::new(AtomicUsize::new(0)),
            opened_apps: Arc::new(Mutex::new(Vec::new())),
            tab_responder: None,
        }
    }

    fn with_checks(checks: Arc<AtomicUsize>) -> Self {
        Self {
            checks,
            opened_apps: Arc::new(Mutex::new(Vec::new())),
            tab_responder: None,
        }
    }

    fn with_tab_responder<F>(responder: F) -> Self
    where
        F: Fn(App) -> OpenedTab + Send + Sync + 'static,
    {
        Self {
            checks: Arc::new(AtomicUsize::new(0)),
            opened_apps: Arc::new(Mutex::new(Vec::new())),
            tab_responder: Some(Arc::new(responder)),
        }
    }
}

impl Transport for FakeTransport {
    fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
        self.checks.fetch_add(1, Ordering::SeqCst);
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        app: App,
        _with_events: bool,
    ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
        self.opened_apps.lock().unwrap().push(app);
        let tab = self.tab_responder.as_ref().map(|make| make(app));
        Box::pin(async move { Ok(tab) })
    }

    fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, SessionResult<Diagnosis>> {
        Box::pin(async { Ok(Diagnosis::default()) })
    }
}

#[tokio::test]
async fn holds_org_and_personal_library_sessions_at_once() {
    let sessions = TeamsLibrarySessions::connect_with_transports(
        AccountId("teams-org".into()),
        Arc::new(FakeTransport::new()),
        AccountId("teams-personal".into()),
        Arc::new(FakeTransport::new()),
    )
    .await
    .expect("both library Sessions should open on fake transports");

    assert_eq!(sessions.org().account_id(), &AccountId("teams-org".into()));
    assert_eq!(sessions.org().kind(), TeamsAccountKind::Org);
    assert_eq!(
        sessions.personal().account_id(),
        &AccountId("teams-personal".into())
    );
    assert_eq!(sessions.personal().kind(), TeamsAccountKind::Personal);
}

#[tokio::test]
async fn org_session_attaches_session_and_poll_session_transports() {
    let session_checks = Arc::new(AtomicUsize::new(0));
    let poll_checks = Arc::new(AtomicUsize::new(0));

    let org = TeamsLibrarySession::connect_org_with_transports(
        AccountId("teams-org".into()),
        Arc::new(FakeTransport::with_checks(Arc::clone(&session_checks))),
        Arc::new(FakeTransport::with_checks(Arc::clone(&poll_checks))),
    )
    .await
    .expect("org session should attach both transports");

    assert_eq!(org.kind(), TeamsAccountKind::Org);
    assert!(
        org.poll_session().is_some(),
        "Org Session must attach poll_session alongside session"
    );
    assert_eq!(session_checks.load(Ordering::SeqCst), 1);
    assert_eq!(poll_checks.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn personal_session_attaches_single_page_fetch_handle() {
    let transport = Arc::new(FakeTransport::with_tab_responder(|_app| {
        let mut channel = TabChannel::new(false);
        tokio::spawn(async move {
            while let Some(cmd) = channel.commands.recv().await {
                let answer = if cmd.method == "Runtime.evaluate" {
                    Ok(json!({
                        "result": {
                            "value": {
                                "results": [
                                    { "status": 200, "body": { "ok": true } }
                                ]
                            }
                        }
                    }))
                } else {
                    Ok(json!({}))
                };
                cmd.respond(answer);
            }
        });
        (channel.control, channel.events)
    }));
    let transport_ref = Arc::clone(&transport);

    let personal = TeamsLibrarySession::connect_personal_with_transport(
        AccountId("teams-personal".into()),
        transport,
    )
    .await
    .expect("personal session should attach one page-fetch transport");

    assert_eq!(personal.kind(), TeamsAccountKind::Personal);
    assert!(
        personal.poll_session().is_none(),
        "Personal Session must use a single page-fetch handle"
    );
    assert_eq!(transport_ref.checks.load(Ordering::SeqCst), 1);

    let response = personal
        .session()
        .send(
            Request::get("https://teams.live.com/api/chatsvc/test"),
            &Scope::new(IC3, "https://ic3.teams.office.com/.default"),
        )
        .await
        .expect("Personal page-fetch request should evaluate in App::Personal tab");
    assert_eq!(response.status, 200);
    assert_eq!(
        *transport_ref.opened_apps.lock().unwrap(),
        vec![App::Personal]
    );
}

/// Both kinds seal their token cache under a session cookie (ADR-0004), so both keep its key.
async fn assert_sign_in_persists_the_msal_key(kind: TeamsAccountKind) {
    let recorded_cdp: Arc<Mutex<Vec<(String, Value)>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded_ref = Arc::clone(&recorded_cdp);
    let transport = Arc::new(FakeTransport::with_tab_responder(move |_app| {
        let mut channel = TabChannel::new(false);
        let recorded = Arc::clone(&recorded_ref);
        tokio::spawn(async move {
            while let Some(cmd) = channel.commands.recv().await {
                recorded
                    .lock()
                    .unwrap()
                    .push((cmd.method.clone(), cmd.params.clone()));
                let answer = if cmd.method == "Storage.getCookies" {
                    Ok(json!({
                        "cookies": [{
                            "name": "msal.cache.encryption",
                            "value": "{\"id\":\"k\",\"key\":\"secret\"}",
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
                    Ok(json!({}))
                };
                cmd.respond(answer);
            }
        });
        (channel.control, channel.events)
    }));

    let session = match kind {
        TeamsAccountKind::Org => {
            TeamsLibrarySession::connect_org_with_transports(
                AccountId("teams-org".into()),
                Arc::clone(&transport) as Arc<dyn Transport>,
                transport,
            )
            .await
        }
        TeamsAccountKind::Personal => {
            TeamsLibrarySession::connect_personal_with_transport(
                AccountId("teams-personal".into()),
                transport,
            )
            .await
        }
    }
    .expect("session");

    let persisted = session
        .persist_msal_key()
        .await
        .expect("persist_msal_key should succeed over CDP");
    assert!(
        persisted,
        "msal.cache.encryption cookie should be persisted"
    );

    // A Personal page also gets its document script; only the cookie calls count here.
    let calls = recorded_cdp.lock().unwrap();
    let calls: Vec<_> = calls
        .iter()
        .filter(|(method, _)| method.starts_with("Storage."))
        .collect();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].0, "Storage.getCookies");
    assert_eq!(calls[1].0, "Storage.setCookies");
    let cookie = &calls[1].1["cookies"][0];
    assert_eq!(cookie["name"], "msal.cache.encryption");
    assert!(
        cookie["expires"].as_u64().unwrap_or(0) > 0,
        "persisted cookie must have an expiry"
    );
}

#[tokio::test]
async fn org_post_sign_in_persists_msal_key_via_cdp() {
    assert_sign_in_persists_the_msal_key(TeamsAccountKind::Org).await;
}

#[tokio::test]
async fn personal_post_sign_in_persists_msal_key_via_cdp() {
    assert_sign_in_persists_the_msal_key(TeamsAccountKind::Personal).await;
}

#[tokio::test]
async fn connect_cdp_fails_openly_when_port_is_unreachable() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let unused_port = listener.local_addr().expect("addr").port();
    drop(listener);

    let err = TeamsLibrarySession::connect_cdp(
        AccountId("teams-org".into()),
        TeamsAccountKind::Org,
        unused_port,
    )
    .await
    .err()
    .expect("closed CDP port must fail openly");

    assert!(!err.to_string().is_empty());
}

#[test]
fn wires_session_chatsvc_and_calling_into_the_provider() {
    // Name a public item from each in-tree engine crate via the Provider facade.
    let session_name = std::any::type_name::<xbabel_teams::teams_engine::session::Session>();
    let chatsvc_name =
        std::any::type_name::<xbabel_teams::teams_engine::chatsvc::personal::PersonalPerson>();
    let calling_name = std::any::type_name::<xbabel_teams::teams_engine::calling::CallEngine>();
    assert!(session_name.contains("Session"));
    assert!(chatsvc_name.contains("PersonalPerson"));
    assert!(calling_name.contains("CallEngine"));
}
