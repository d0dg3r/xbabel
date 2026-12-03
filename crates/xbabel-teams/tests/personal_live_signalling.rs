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
use xbabel_core::{AccountId, CallProvider};
use xbabel_teams::personal_call::{
    LivePersonalCallTransport, TeamsPersonalLibraryCall, request_personal_turn_grant,
};

#[test]
fn personal_outbound_signalling_uses_skype_flightproxy_conv_and_cc_not_epconv() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsPersonalLibraryCall::connected(
        AccountId("teams-personal".into()),
        LivePersonalCallTransport::recording(Rc::clone(&log)),
    );
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";

    call.place_call(conversation_id)
        .expect("outbound Personal signalling accepts the 1:1 Conversation");

    let lines = log.borrow().join("\n");
    assert!(
        lines.contains("https://api.flightproxy.skype.com/api/v2/cp/")
            && lines.contains("conv.skype.com/conv/")
            && lines.contains("updateEndpointState")
            && lines.contains("cc.skype.com/cc/v1/incoming")
            && lines.contains("cc.skype.com/cc/v1/forked"),
        "Personal signalling must use Skype flightproxy conv and cc, got {lines}"
    );
    assert!(
        !lines.contains("epconv") && !lines.contains("flightproxy.teams.microsoft.com"),
        "Personal signalling must not use the Org epconv route, got {lines}"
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
                                            "username": "turn-user",
                                            "password": "TURN-PASSWORD-FAKE"
                                        }],
                                        "skypeToken": "SKYPETOKEN-FAKE",
                                        "cookie": "COOKIE-FAKE",
                                        "access_token": "BEARER-FAKE"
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
