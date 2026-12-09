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
use xbabel_core::{
    AccountId, CallCommand, CallProvider, CallStartMedia, CallTarget, Participant, ProviderError,
};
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
        if url == "https://api.flightproxy.skype.com/api/v2/cpconv" {
            // The `cpconv` 201 answer names the **Call**'s own conv backend links.
            return Ok(serde_json::json!({
                "state": { "isMultiParty": false },
                "links": {
                    "leave": "https://conv-euno-06-prod-aks.conv.skype.com/conv/CALL-1/leave",
                    "updateEndpointState":
                        "https://conv-euno-06-prod-aks.conv.skype.com/conv/CALL-1/updateEndpointState"
                }
            }));
        }
        Ok(serde_json::json!({}))
    }

    fn accept_ringing(&mut self, label: &str) -> Result<(), ProviderError> {
        let marker = if label == "Accept with video" {
            "accept-video"
        } else {
            "accept-audio"
        };
        self.calls.borrow_mut().push(marker.to_owned());
        Ok(())
    }
}

#[test]
fn personal_place_posts_cpconv_audio_invitation() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut transport = LivePersonalCallTransport::on_page(page);

    transport
        .place("19:me-personal_mia-personal@unq.gbl.spaces")
        .expect("page-fetch place accepts the 1:1 Conversation");

    let invitation = calls.borrow().iter().find_map(|line| {
        let rest = line.strip_prefix("POST https://api.flightproxy.skype.com/api/v2/cpconv ")?;
        serde_json::from_str::<serde_json::Value>(rest).ok()
    });
    let body = invitation.expect("place posts one cpconv invitation");
    assert_eq!(
        body["callInvitation"]["callModalities"][0].as_str(),
        Some("Audio")
    );
    assert_eq!(
        body["callInvitation"]["mediaContent"]["contentType"].as_str(),
        Some("application/sdp-ngc-1.0")
    );
    assert_eq!(
        body["conversationRequest"]["applicationType"].as_str(),
        Some("TFL")
    );
    assert_eq!(
        body["conversationRequest"]["suppressDialout"].as_bool(),
        Some(false)
    );
    assert!(
        body["callInvitation"]["mediaContent"].get("blob").is_none(),
        "SDP stays in the page, got {}",
        body["callInvitation"]["mediaContent"]
    );
}

#[test]
fn personal_place_does_not_post_an_empty_conv_or_cc_body() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut transport = LivePersonalCallTransport::on_page(page);

    transport
        .place("19:me-personal_mia-personal@unq.gbl.spaces")
        .expect("page-fetch place accepts the 1:1 Conversation");

    let lines = calls.borrow().clone();
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("POST https://api.flightproxy.skype.com/api/v2/cpconv ")),
        "place still posts the audio invitation, got {lines:?}"
    );
    for line in &lines {
        let conv_or_cc =
            line.contains("/conv.skype.com/conv/") || line.contains("/cc.skype.com/cc/");
        assert!(
            !(conv_or_cc && line.ends_with(" {}")),
            "an empty body is not a Personal invitation, got {line}"
        );
    }
}

#[test]
fn personal_incoming_progress_becomes_an_incoming_call() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams:personal:4".into()),
        LivePersonalCallTransport::on_page(page),
    );

    call.ingest_incoming_progress(&json!({
        "participants": {
            "from": { "id": "8:live:ada", "displayName": "Ada" }
        }
    }))
    .expect("incoming progress is a ring");

    let offer = call
        .take_incoming_offer()
        .expect("progress becomes an incoming Call");
    assert_eq!(offer.caller.id, "8:live:ada");
    assert_eq!(offer.caller.display_name, "Ada");
    assert!(!offer.video);
    assert!(!offer.is_group);
}

#[test]
fn personal_dial_puts_the_live_callee_on_cpconv() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams:personal:4".into()),
        LivePersonalCallTransport::on_page(page),
    );

    call.dispatch_call_command(CallCommand::Dial {
        target: CallTarget::People {
            conversation_id: "19:me-personal_mia-personal@unq.gbl.spaces".into(),
            callees: vec![Participant {
                id: "8:live:ada".into(),
                display_name: "Ada".into(),
                email: None,
            }],
        },
        media: CallStartMedia::Audio,
    })
    .expect("dial the Personal 1:1");

    let invitation = calls.borrow().iter().find_map(|line| {
        let rest = line.strip_prefix("POST https://api.flightproxy.skype.com/api/v2/cpconv ")?;
        serde_json::from_str::<serde_json::Value>(rest).ok()
    });
    let body = invitation.expect("dial posts cpconv");
    assert_eq!(
        body["participants"]["to"][0]["id"].as_str(),
        Some("8:live:ada")
    );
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
        lines.contains("POST https://api.flightproxy.skype.com/api/v2/cpconv"),
        "Personal place posts the flightproxy audio invitation, got {lines}"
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
        lines.contains(
            "POST https://api.flightproxy.skype.com/api/v2/cp/conv-euno-06-prod-aks.conv.skype.com/conv/CALL-1/leave"
        ),
        "hang up must post the Call's own flightproxy leave, got {lines}"
    );
    assert!(
        !lines.contains("conv/19%3A"),
        "the chat id is not the Call's conv id, got {lines}"
    );
    assert!(
        !lines.contains("epconv"),
        "hang up must not use the Org epconv route, got {lines}"
    );
}

#[test]
fn personal_answer_presses_the_page_accept_and_posts_no_conv_metadata() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams:personal:4".into()),
        LivePersonalCallTransport::on_page(page),
    );
    call.ingest_incoming_progress(&json!({
        "participants": {
            "from": { "id": "8:live:ada", "displayName": "Ada" }
        },
        "groupChat": { "threadId": "19:me-personal_ada@unq.gbl.spaces" }
    }))
    .expect("incoming progress rings");

    call.answer().expect("answer the Personal call");

    let lines = calls.borrow().join("\n");
    assert!(
        lines.contains("accept-audio"),
        "answer must press the page Accept with audio, got {lines}"
    );
    assert!(
        !lines.contains("updateEndpointMetadata") && !lines.contains("epconv"),
        "the page posts the endpoint metadata on the call's own conv id, got {lines}"
    );
}

#[test]
fn personal_incoming_answer_accepts_on_the_page_without_a_conversation_id() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })));
    let mut call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams:personal:4".into()),
        LivePersonalCallTransport::on_page(page),
    );
    call.ingest_incoming_progress(&json!({
        "participants": {
            "from": { "id": "8:live:ada", "displayName": "Ada" }
        }
    }))
    .expect("incoming progress rings");

    call.answer()
        .expect("answering an incoming Personal Call accepts it on the page");

    let lines = calls.borrow().join("\n");
    assert!(
        lines.contains("accept-audio"),
        "answer must use the page Accept with audio control, got {lines}"
    );
    assert!(
        !lines.contains("not researched"),
        "a missing conversation id must not bring back the signalling gate, got {lines}"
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
        lines.contains("conv/CALL-1/leave") && lines.contains("\"reason\":\"reject\""),
        "reject must post the Call's own flightproxy leave, got {lines}"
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
        lines.contains("conv/CALL-1/updateEndpointState") && lines.contains("\"isMuted\":true"),
        "mute must post the Call's own endpoint state, got {lines}"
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
fn personal_turn_flat_grant_without_password_is_a_relay_token() {
    let body = serde_json::json!({
        "expires": 604800,
        "realm": "edge.skype.com",
        "username": "turn-user"
    });
    let grant = xbabel_teams::teams_engine::calling::personal_turn::grant_from_page(&body)
        .expect("a stripped flat trap grant is a relay token");
    assert_eq!(grant.realm, "edge.skype.com");
    assert_eq!(grant.username, "turn-user");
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

/// Takes until the background page read finished; `None` when it found no ring in time.
fn take_offer_once_read(call: &mut impl CallProvider) -> Option<xbabel_core::IncomingCallOffer> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Some(offer) = call.take_incoming_offer() {
            return Some(offer);
        }
        if std::time::Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn personal_calling_trouter_progress_becomes_an_incoming_call() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let expressions = Arc::new(Mutex::new(Vec::new()));
    let session = runtime
        .block_on(Session::with_transport(
            Arc::new(ProgressFramePage::new(Arc::clone(&expressions))),
            SessionConfig::for_personal(),
        ))
        .expect("personal page session");

    runtime
        .block_on(xbabel_teams::personal_call::start_personal_calling_trouter(
            &session,
        ))
        .expect("ringable calling Trouter");

    let mut call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams:personal:4".into()),
        LivePersonalCallTransport::from_session(runtime.handle().clone(), session),
    );

    let offer =
        take_offer_once_read(&mut call).expect("the Trouter progress frame is an incoming Call");
    assert_eq!(offer.caller.id, "8:live:ada");
    assert_eq!(offer.caller.display_name, "Ada");
    assert!(
        !format!("{offer:?}").contains("TURN-PASSWORD-FAKE"),
        "the incoming Call must not carry the TURN password, got {offer:?}"
    );
}

#[test]
fn personal_page_forked_attach_reaches_the_hub_when_the_side_socket_is_empty() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let expressions = Arc::new(Mutex::new(Vec::new()));
    let session = runtime
        .block_on(Session::with_transport(
            Arc::new(PageRingWithoutSideSocket::new(Arc::clone(&expressions))),
            SessionConfig::for_personal(),
        ))
        .expect("personal page session");

    runtime
        .block_on(xbabel_teams::personal_call::start_personal_calling_trouter(
            &session,
        ))
        .expect("ringable calling Trouter");

    let mut call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams:personal:4".into()),
        LivePersonalCallTransport::from_session(runtime.handle().clone(), session),
    );

    let offer = take_offer_once_read(&mut call).expect(
        "the page incoming progress is an incoming Call when the side socket stored nothing",
    );
    assert_eq!(offer.caller.id, "8:live:ada");
    assert_eq!(offer.caller.display_name, "Ada");
}

#[test]
fn personal_poll_installs_the_attach_listener_when_the_page_lost_it() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let expressions = Arc::new(Mutex::new(Vec::new()));
    let session = runtime
        .block_on(Session::with_transport(
            Arc::new(PageRingWithoutSideSocket::new(Arc::clone(&expressions))),
            SessionConfig::for_personal(),
        ))
        .expect("personal page session");

    let mut call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams:personal:4".into()),
        LivePersonalCallTransport::from_session(runtime.handle().clone(), session),
    );

    let offer = take_offer_once_read(&mut call)
        .expect("a poll with no listener still keeps the forked attach caller");
    assert_eq!(offer.caller.id, "8:live:ada");
    assert_eq!(offer.caller.display_name, "Ada");
}

#[tokio::test]
async fn personal_calling_trouter_keeps_a_progress_frame() {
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
        recorded.contains(".last") && !recorded.contains("onmessage = function () {}"),
        "calling Trouter must keep a progress frame, got {recorded}"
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

struct ProgressFramePage {
    expressions: Arc<Mutex<Vec<String>>>,
    frames_left: Arc<Mutex<u8>>,
}

impl ProgressFramePage {
    fn new(expressions: Arc<Mutex<Vec<String>>>) -> Self {
        Self {
            expressions,
            frames_left: Arc::new(Mutex::new(1)),
        }
    }
}

impl Transport for ProgressFramePage {
    fn check(&self) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        app: App,
        _with_events: bool,
    ) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
        let expressions = Arc::clone(&self.expressions);
        let frames_left = Arc::clone(&self.frames_left);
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
                        let expression = cmd.params["expression"].as_str().unwrap_or("");
                        let reading_frame = expression.contains("JSON.parse(raw)")
                            && expression.contains("__xbabelPersonalCallingTrouter");
                        let value = if reading_frame {
                            let mut left = frames_left.lock().expect("frames");
                            if *left == 0 {
                                json!(null)
                            } else {
                                *left -= 1;
                                json!({
                                    "participants": {
                                        "from": { "id": "8:live:ada", "displayName": "Ada" }
                                    },
                                    "turnPassword": "TURN-PASSWORD-FAKE"
                                })
                            }
                        } else {
                            json!({
                                "host": "go.trouter.teams.microsoft.com",
                                "ringable": true,
                                "started": true
                            })
                        };
                        cmd.respond(Ok(json!({ "result": { "value": value } })));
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

/// The live Personal page rings on the forked `attach` response while the side
/// socket at `go.trouter` stores nothing. The hub only sees that ring when the
/// listener keeps the caller from that response.
struct PageRingWithoutSideSocket {
    expressions: Arc<Mutex<Vec<String>>>,
}

impl PageRingWithoutSideSocket {
    fn new(expressions: Arc<Mutex<Vec<String>>>) -> Self {
        Self { expressions }
    }
}

impl Transport for PageRingWithoutSideSocket {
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
                        let expression = cmd.params["expression"].as_str().unwrap_or("");
                        let reading_frame = expression.contains("JSON.parse(raw)")
                            && expression.contains("__xbabelPersonalCallingTrouter");
                        let value = if reading_frame {
                            let watched =
                                expressions
                                    .lock()
                                    .expect("expressions")
                                    .iter()
                                    .any(|script| {
                                        script.contains("cc/v1/forked")
                                            && script.contains("/attach")
                                            && script.contains(".last")
                                            && script.contains("window.fetch")
                                    });
                            if watched {
                                json!({
                                    "participants": {
                                        "from": { "id": "8:live:ada", "displayName": "Ada" }
                                    }
                                })
                            } else {
                                json!(null)
                            }
                        } else {
                            json!({
                                "host": "go.trouter.teams.microsoft.com",
                                "ringable": true,
                                "started": true
                            })
                        };
                        cmd.respond(Ok(json!({ "result": { "value": value } })));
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
