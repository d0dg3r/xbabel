//! Personal live signalling and TURN — headless, no browser, no tokens on disk.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use chatsvc::messages::MessageTransport;
use chatsvc::personal::{CHATSVC_CONVERSATIONS, CSA_UPDATES, PersonalCookieTransport};
use serde_json::json;
use session::{
    App, BoxFuture, Diagnosis, OpenedTab, Request, Session, SessionConfig, TabChannel, Transport,
};
use xbabel_core::{AccountId, CallProvider, ProviderError};
use xbabel_teams::personal_call::{
    LivePersonalCallTransport, PersonalCallTransport, PersonalPageExchange,
    TeamsPersonalLibraryCall, request_personal_turn_grant,
};

struct RecordingPage {
    calls: Rc<RefCell<Vec<String>>>,
}

impl PersonalPageExchange for RecordingPage {
    fn exchange(
        &mut self,
        method: &str,
        url: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ProviderError> {
        let rendered = format!("{method} {url} {body}");
        assert!(
            !rendered.contains("TURN-PASSWORD-FAKE")
                && !rendered.contains("SKYPETOKEN-FAKE")
                && !rendered.contains("COOKIE-FAKE"),
            "page exchange must not carry secrets, got {rendered}"
        );
        self.calls
            .borrow_mut()
            .push(format!("{method} {url} {body}"));
        if url == "https://edge.skype.com/trap/tokens" {
            return Ok(serde_json::json!({
                "tokens": [{
                    "realm": "edge.skype.com",
                    "username": "turn-user"
                }]
            }));
        }
        Ok(serde_json::json!({}))
    }
}

#[test]
fn personal_place_posts_skype_flightproxy_conv_and_cc() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut transport = LivePersonalCallTransport::on_page(page);
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";

    transport
        .place(conversation_id)
        .expect("page-fetch place accepts the 1:1 Conversation");

    let lines = calls.borrow().join("\n");
    assert!(
        lines.contains("POST https://api.flightproxy.skype.com/api/v2/cp/")
            && lines.contains("conv.skype.com/conv/")
            && lines.contains("updateEndpointState")
            && lines.contains("cc.skype.com/cc/v1/incoming")
            && lines.contains("cc.skype.com/cc/v1/forked"),
        "Personal place must post Skype flightproxy conv and cc, got {lines}"
    );
    assert!(
        !lines.contains("epconv") && !lines.contains("flightproxy.teams.microsoft.com"),
        "Personal place must not use the Org epconv route, got {lines}"
    );
}

#[test]
fn personal_place_fetches_edge_skype_turn_without_work_ic3() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut transport = LivePersonalCallTransport::on_page(page);
    transport
        .place("19:me-personal_mia-personal@unq.gbl.spaces")
        .expect("place fetches TURN inside the page");

    let lines = calls.borrow().join("\n");
    assert!(
        lines.contains("GET https://edge.skype.com/trap/tokens"),
        "TURN must be fetched from edge.skype.com during place, got {lines}"
    );
    assert!(
        !lines.contains("teams.microsoft.com/trap/tokens")
            && !lines.contains("Teams.AccessAsUser.All")
            && !lines.contains("ic3.teams.office.com"),
        "work IC3 is not the Personal TURN credential, got {lines}"
    );
}

#[test]
fn personal_hangup_posts_skype_flightproxy_leave() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut transport = LivePersonalCallTransport::on_page(page);
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
    transport
        .place(conversation_id)
        .expect("place before hang up");

    transport
        .hangup()
        .expect("hang up leaves the Personal conversation");

    let lines = calls.borrow().join("\n");
    assert!(
        lines.contains("POST https://api.flightproxy.skype.com/api/v2/cp/")
            && lines.contains("conv.skype.com/conv/")
            && lines.contains("/leave"),
        "hang up must post Skype flightproxy leave, got {lines}"
    );
    assert!(
        !lines.contains("epconv"),
        "hang up must not use the Org epconv route, got {lines}"
    );
}

#[test]
fn personal_answer_posts_skype_flightproxy_endpoint_metadata() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut transport = LivePersonalCallTransport::on_page(page);
    transport
        .place("19:me-personal_mia-personal@unq.gbl.spaces")
        .expect("place before answer");

    transport.answer().expect("answer the Personal call");

    let lines = calls.borrow().join("\n");
    assert!(
        lines.contains("updateEndpointMetadata"),
        "answer must post conversation endpoint metadata, got {lines}"
    );
    assert!(
        !lines.contains("epconv"),
        "answer must not use Org epconv, got {lines}"
    );
}

#[test]
fn personal_reject_posts_skype_flightproxy_leave() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut transport = LivePersonalCallTransport::on_page(page);
    transport
        .place("19:me-personal_mia-personal@unq.gbl.spaces")
        .expect("place before reject");

    transport.reject().expect("reject the Personal call");

    let lines = calls.borrow().join("\n");
    assert!(
        lines.contains("/leave") && lines.contains("\"reason\":\"reject\""),
        "reject must post Skype flightproxy leave, got {lines}"
    );
    assert!(
        !lines.contains("epconv"),
        "reject must not use Org epconv, got {lines}"
    );
}

#[test]
fn personal_mute_posts_skype_flightproxy_endpoint_state() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut transport = LivePersonalCallTransport::on_page(page);
    transport
        .place("19:me-personal_mia-personal@unq.gbl.spaces")
        .expect("place before mute");

    transport.set_muted(true).expect("mute the Personal call");

    let lines = calls.borrow().join("\n");
    assert!(
        lines.contains("updateEndpointState") && lines.contains("\"isMuted\":true"),
        "mute must post endpoint state, got {lines}"
    );
    assert!(
        !lines.contains("epconv"),
        "mute must not use Org epconv, got {lines}"
    );
}

#[test]
fn personal_turn_body_that_still_has_a_password_is_rejected() {
    let body = serde_json::json!({
        "tokens": [{
            "realm": "edge.skype.com",
            "username": "turn-user",
            "password": "TURN-PASSWORD-FAKE"
        }],
        "skypeToken": "SKYPETOKEN-FAKE"
    });
    let err = xbabel_teams::teams_engine::calling::personal_turn::grant_from_page(&body)
        .expect_err("a trap body that still has a password must not become a Rust grant");
    assert!(
        !err.contains("TURN-PASSWORD-FAKE") && !err.contains("SKYPETOKEN-FAKE"),
        "the rejection must not echo the secret, got {err}"
    );
    let script =
        include_str!("../../../vendor/teams-engine/crates/chatsvc/assets/personal_cookie_fetch.js");
    assert!(
        script.contains("stripPersonalSecrets(body)")
            && script.contains("password")
            && script.contains("skypeToken"),
        "the page script must strip the password and SkypeToken before Rust sees the body"
    );
}

#[test]
fn personal_page_signalling_reports_audio_ready() {
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::new(RefCell::new(Vec::new())),
        })));
    let call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams-personal".into()),
        LivePersonalCallTransport::on_page(page),
    );
    assert!(
        call.audio_call_ready(),
        "a page that can place, answer, reject, hang up, and mute opens the Personal gate"
    );
}

#[test]
fn personal_url_log_does_not_open_the_call_signalling_gate() {
    use xbabel_core::ProviderErrorKind;

    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams-personal".into()),
        LivePersonalCallTransport::recording(Rc::clone(&log)),
    );
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";

    let err = call
        .place_call(conversation_id)
        .expect_err("a URL list is not Personal place");
    assert_eq!(err.kind, ProviderErrorKind::NotResearched);
    assert!(call.call_state().is_none());
    assert!(
        log.borrow().is_empty(),
        "URL strings must not be logged as a successful place, got {:?}",
        log.borrow()
    );
}

#[tokio::test]
async fn personal_calling_trouter_starts_on_go_trouter_without_chat_realtime() {
    let expressions = Arc::new(Mutex::new(Vec::new()));
    let session = Session::with_transport(
        Arc::new(RecordingPersonalPage::new(Arc::clone(&expressions))),
        SessionConfig::for_personal(),
    )
    .await
    .expect("personal page session");

    xbabel_teams::personal_call::start_personal_calling_trouter(&session)
        .await
        .expect("ringable calling Trouter");

    let recorded = expressions.lock().expect("expressions").join("\n");
    assert!(
        recorded.contains("wss://go.trouter.teams.microsoft.com"),
        "calling Trouter must use go.trouter, got {recorded}"
    );
    assert!(
        recorded.contains("ringable"),
        "calling Trouter must be ringable, got {recorded}"
    );
    assert!(
        !recorded.contains("unifiedPresenceService")
            && !recorded.contains("typing")
            && !recorded.contains("/api/chatsvc/"),
        "calling Trouter must not start Presence, typing, or chat realtime, got {recorded}"
    );
}

#[tokio::test]
async fn personal_turn_grant_is_a_skype_token_page_fetch_without_secrets_in_rust() {
    let expressions = Arc::new(Mutex::new(Vec::new()));
    let session = Session::with_transport(
        Arc::new(RecordingPersonalPage::new(Arc::clone(&expressions))),
        SessionConfig::for_personal(),
    )
    .await
    .expect("personal page session");

    let grant = request_personal_turn_grant(&session)
        .await
        .expect("Personal TURN grant from the page");

    assert_eq!(grant.realm, "edge.skype.com");
    assert_eq!(grant.username, "turn-user");

    let recorded = expressions.lock().expect("expressions").join("\n");
    assert!(
        recorded.contains("https://edge.skype.com/trap/tokens"),
        "TURN must be requested from edge.skype.com, got {recorded}"
    );
    assert!(
        recorded.contains("X-Skypetoken") && recorded.contains("authz/consumer"),
        "the page fetch must carry a SkypeToken from consumer authz, got {recorded}"
    );
    assert!(
        !recorded.contains("Teams.AccessAsUser.All")
            && !recorded.contains("ic3.teams.office.com")
            && !recorded.contains("https://teams.microsoft.com/trap/tokens"),
        "work IC3 is not the Personal TURN credential, got {recorded}"
    );

    let visible = format!("{grant:?}");
    for secret in [
        "TURN-PASSWORD-FAKE",
        "SKYPETOKEN-FAKE",
        "COOKIE-FAKE",
        "BEARER-FAKE",
    ] {
        assert!(
            !visible.contains(secret) && !recorded.contains(secret),
            "Rust-visible TURN fixture must not contain {secret}"
        );
    }
}

#[tokio::test]
async fn personal_page_fetch_reaches_signalling_and_turn_while_chat_stays_on_teams_live() {
    let expressions = Arc::new(Mutex::new(Vec::new()));
    let session = Session::with_transport(
        Arc::new(RecordingPersonalPage::new(Arc::clone(&expressions))),
        SessionConfig::for_personal(),
    )
    .await
    .expect("personal page session");
    let transport = PersonalCookieTransport::new(&session);

    assert!(
        CSA_UPDATES.starts_with("https://teams.live.com/")
            && CHATSVC_CONVERSATIONS.starts_with("https://teams.live.com/"),
        "chat fetch stays on teams.live.com"
    );
    transport
        .send(Request::get(CSA_UPDATES))
        .await
        .expect("chat page-fetch on teams.live.com");
    transport
        .send(Request::get(
            "https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/19%3Aabc/updateEndpointState",
        ))
        .await
        .expect("Personal conv signalling host");
    transport
        .send(Request::get(
            "https://api.flightproxy.skype.com/api/v2/cp/cc.skype.com/cc/v1/forked",
        ))
        .await
        .expect("Personal call-control host");
    transport
        .send(Request::get("https://edge.skype.com/trap/tokens"))
        .await
        .expect("Personal TURN host");

    assert!(
        transport
            .send(Request::get(calling::signaling::EPCONV_URL))
            .await
            .is_err(),
        "Personal page-fetch must refuse the Org epconv route"
    );
    assert!(
        transport
            .send(Request::get("https://teams.microsoft.com/trap/tokens"))
            .await
            .is_err(),
        "work trap tokens are not a Personal page-fetch host"
    );
    assert!(
        transport
            .send(Request::get("https://evil.example/trap/tokens"))
            .await
            .is_err(),
        "unlisted hosts stay refused"
    );

    let recorded = expressions.lock().expect("expressions").join("\n");
    assert!(
        recorded.contains("https://teams.live.com/api/csa/"),
        "chat fetch must stay on teams.live.com, got {recorded}"
    );
    assert!(
        recorded.contains("https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/")
            && recorded.contains("https://api.flightproxy.skype.com/api/v2/cp/cc.skype.com/cc/v1/"),
        "signalling hosts must be fetched, got {recorded}"
    );
    assert!(
        recorded.contains("https://edge.skype.com/trap/tokens"),
        "TURN host must be fetched, got {recorded}"
    );
    assert!(
        !recorded.contains("epconv") && !recorded.contains("evil.example"),
        "refused hosts must not be fetched, got {recorded}"
    );
}

struct RecordingPersonalPage {
    expressions: Arc<Mutex<Vec<String>>>,
}

impl RecordingPersonalPage {
    fn new(expressions: Arc<Mutex<Vec<String>>>) -> Self {
        Self { expressions }
    }
}

impl Transport for RecordingPersonalPage {
    fn check(&self) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        app: App,
        _with_events: bool,
    ) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
        let expressions = Arc::clone(&self.expressions);
        Box::pin(async move {
            if app != App::Personal {
                return Ok(None);
            }
            let mut channel = TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(cmd) = channel.commands.recv().await {
                    if cmd.method == "Runtime.evaluate" {
                        if let Some(expression) = cmd.params["expression"].as_str() {
                            expressions
                                .lock()
                                .expect("expressions")
                                .push(expression.to_owned());
                        }
                        cmd.respond(Ok(json!({
                            "result": {
                                "value": {
                                    "status": 200,
                                    "body": {
                                        "tokens": [{
                                            "realm": "edge.skype.com",
                                            "username": "turn-user"
                                        }]
                                    }
                                }
                            }
                        })));
                    } else {
                        cmd.respond(Ok(json!({})));
                    }
                }
            });
            Ok(Some((channel.control, channel.events)))
        })
    }

    fn wake(&self, _app: App) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(&self) -> BoxFuture<'_, session::Result<Diagnosis>> {
        Box::pin(async { Ok(Diagnosis::default()) })
    }
}
