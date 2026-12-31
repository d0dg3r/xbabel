//! Teams Personal **Presence** from the consumer presence service on `teams.live.com`
//! (`getpresence`), through the Personal page fetch. No browser, no tokens.

use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_core::{AccountId, ChatProvider, PresenceProvider, PresenceStatus};
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};

const ME: &str = "8:live:joe";
const ADA: &str = "8:live:ada";
const BOB: &str = "8:live:bob";
const GETPRESENCE: &str = "https://teams.live.com/ups/global/v1/presence/getpresence/";

/// Fake Personal page: answers `getpresence` with the scripted status and body.
#[derive(Clone)]
struct PresencePage {
    answer: Arc<Mutex<(u16, Value)>>,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl PresencePage {
    fn answering(status: u16, body: Value) -> Self {
        Self {
            answer: Arc::new(Mutex::new((status, body))),
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }
}

impl MessageTransport for PresencePage {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let listing = request.url.contains("/api/csa/");
        self.requests.lock().unwrap().push(request);
        let (status, body) = if listing {
            (200, one_direct_with_ada())
        } else {
            self.answer.lock().unwrap().clone()
        };
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

/// CSA listing: one Direct with Ada whose last message the signed-in **Account** wrote.
fn one_direct_with_ada() -> Value {
    json!({
        "chats": [{
            "id": "19:ada_joe@unq.gbl.spaces",
            "isOneOnOne": true,
            "title": "",
            "isLastMessageFromMe": true,
            "lastMessage": {
                "content": "hi",
                "from": format!("https://teams.live.com/api/chatsvc/consumer/v1/users/ME/contacts/{ME}")
            },
            "members": [{"mri": ADA, "friendlyName": "Ada"}, {"mri": ME, "friendlyName": "Joe"}]
        }],
        "teams": [],
        "metadata": {"syncToken": "x"}
    })
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
}

fn personal_chat(
    runtime: &tokio::runtime::Runtime,
    page: &PresencePage,
) -> TeamsPersonalLibraryChat {
    TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
        .with_my_user_id(ME)
        .with_live_page_fetch(
            runtime.handle().clone(),
            Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
        )
}

#[test]
fn a_presence_refresh_posts_one_getpresence_with_the_participants_and_the_own_mri() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([]));
    let chat = personal_chat(&runtime, &page);

    chat.refresh_presence(&[ADA.to_owned(), BOB.to_owned()])
        .expect("presence refresh");

    let requests = page.requests();
    assert_eq!(requests.len(), 1, "one getpresence for the whole list");
    assert_eq!(requests[0].method, Method::Post);
    assert_eq!(requests[0].url, GETPRESENCE);
    assert_eq!(
        requests[0].body,
        Some(json!([{"mri": ADA}, {"mri": BOB}, {"mri": ME}]))
    );
    assert!(
        requests[0].headers.iter().all(|(name, _)| {
            let name = name.to_ascii_lowercase();
            !["authorization", "cookie", "token", "skype"]
                .iter()
                .any(|secret| name.contains(secret))
        }),
        "no token or cookie leaves Rust; the page adds them"
    );
}

/// A captured-shape `getpresence` entry (no etag kept).
fn entry(mri: &str, availability: &str) -> Value {
    json!({
        "mri": mri,
        "presence": {"availability": availability, "activity": availability, "deviceType": "Mobile"},
        "etagMatch": false,
        "status": 20000
    })
}

#[test]
fn participant_presence_maps_available_and_busy_from_the_getpresence_answer() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([entry(ADA, "Available"), entry(BOB, "Busy")]));
    let chat = personal_chat(&runtime, &page);

    chat.refresh_presence(&[ADA.to_owned(), BOB.to_owned()])
        .expect("presence refresh");

    let presence = chat.presence();
    assert_eq!(
        presence.presence_for_participant(ADA),
        Ok(PresenceStatus::Available)
    );
    assert_eq!(
        presence.presence_for_participant(BOB),
        Ok(PresenceStatus::Busy)
    );
}

#[test]
fn an_availability_the_hub_does_not_know_is_unknown() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([entry(ADA, "Wandering")]));
    let chat = personal_chat(&runtime, &page);

    chat.refresh_presence(&[ADA.to_owned()])
        .expect("presence refresh");

    assert_eq!(chat.take_direct_presence(), Some((ADA.to_owned(), None)));
    chat.presence()
        .presence_for_participant(ADA)
        .expect_err("an unknown reading is no Presence");
}

/// An entry without a device type.
fn entry_without_device(mri: &str, availability: &str) -> Value {
    json!({"mri": mri, "presence": {"availability": availability, "activity": availability}})
}

#[test]
fn a_personal_offline_without_a_device_is_unknown_and_with_one_stays_offline() {
    let runtime = runtime();
    for (answer, expected) in [
        (entry_without_device(ADA, "Offline"), None),
        (entry(ADA, "Offline"), Some(PresenceStatus::Offline)),
        (
            entry_without_device(ADA, "Away"),
            Some(PresenceStatus::Away),
        ),
    ] {
        let page = PresencePage::answering(200, json!([answer]));
        let chat = personal_chat(&runtime, &page);

        chat.refresh_presence(&[ADA.to_owned()])
            .expect("presence refresh");

        assert_eq!(
            chat.take_direct_presence(),
            Some((ADA.to_owned(), expected)),
            "{answer}"
        );
    }
}

/// The own **Account** keeps the older rule: whatever is not known is Offline.
#[test]
fn the_own_personal_presence_stays_offline_without_a_device() {
    let runtime = runtime();
    for availability in ["Offline", "Wandering"] {
        let page = PresencePage::answering(200, json!([entry_without_device(ME, availability)]));
        let chat = personal_chat(&runtime, &page);

        chat.refresh_presence(&[ADA.to_owned()])
            .expect("presence refresh");

        assert_eq!(
            chat.presence().current_presence(),
            Ok(PresenceStatus::Offline),
            "{availability}"
        );
    }
}

#[test]
fn a_participant_missing_from_the_answer_stays_an_error_not_available() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([entry(ADA, "Available")]));
    let chat = personal_chat(&runtime, &page);

    chat.refresh_presence(&[ADA.to_owned(), BOB.to_owned()])
        .expect("presence refresh");

    chat.presence()
        .presence_for_participant(BOB)
        .expect_err("no answer for Bob is no Presence for Bob");
}

#[test]
fn current_presence_is_the_own_mri_from_the_same_answer() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([entry(ADA, "Available"), entry(ME, "Busy")]));
    let chat = personal_chat(&runtime, &page);

    chat.refresh_presence(&[ADA.to_owned()])
        .expect("presence refresh");

    assert_eq!(chat.presence().current_presence(), Ok(PresenceStatus::Busy));
}

#[test]
fn a_refused_getpresence_returns_the_provider_error_and_keeps_the_known_values() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([entry(ADA, "Busy")]));
    let chat = personal_chat(&runtime, &page);
    chat.refresh_presence(&[ADA.to_owned()])
        .expect("first presence refresh");
    *page.answer.lock().unwrap() = (403, json!({}));

    let err = chat
        .refresh_presence(&[ADA.to_owned()])
        .expect_err("a refused getpresence is an error");

    assert_eq!(err.message, "Personal presence failed (HTTP 403)");
    assert_eq!(
        chat.presence().presence_for_participant(ADA),
        Ok(PresenceStatus::Busy)
    );
}

#[test]
fn the_own_mri_learned_from_the_listing_joins_the_getpresence_list() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([]));
    let chat = TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
        .with_live_page_fetch(
            runtime.handle().clone(),
            Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
        );
    chat.list_conversations().expect("Personal listing");

    chat.refresh_presence(&[ADA.to_owned()])
        .expect("presence refresh");

    let posted = page
        .requests()
        .into_iter()
        .find(|request| request.url == GETPRESENCE)
        .expect("getpresence posted");
    assert_eq!(posted.body, Some(json!([{"mri": ADA}, {"mri": ME}])));
}

/// Live 2026-12-10: an id that is no MRI in the body made Teams answer 400 to the whole
/// `getpresence`. Only MRIs go out.
#[test]
fn an_id_without_the_mri_prefix_is_left_out_of_the_getpresence_body() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([]));
    let chat = personal_chat(&runtime, &page);

    chat.refresh_presence(&["not-an-mri".to_owned(), ADA.to_owned()])
        .expect("presence refresh");

    assert_eq!(
        page.requests()[0].body,
        Some(json!([{"mri": ADA}, {"mri": ME}]))
    );
}

#[test]
fn no_getpresence_goes_out_when_no_mri_is_left_to_ask() {
    let runtime = runtime();
    let page = PresencePage::answering(400, json!({}));
    let chat = TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
        .with_live_page_fetch(
            runtime.handle().clone(),
            Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
        );

    let _ = chat.refresh_presence(&["not-an-mri".to_owned()]);

    assert!(
        page.requests().is_empty(),
        "no own MRI and no Participant MRI: nothing to ask Teams"
    );
}

/// The Hub keys an Org peer of a Personal 1:1 by its bare objectId (`8:orgid:` stripped).
const ORG_PEER: &str = "3f2c1e5a-0b7d-4c1e-9a55-2d0c6f1b7e42";

/// Capture 2026-12-10 16:47–16:53: the Teams web page asks the consumer service for an Org peer
/// as `8:orgid:<guid>` and gets 200.
#[test]
fn an_org_peer_objectid_is_asked_as_its_orgid_mri() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([]));
    let chat = personal_chat(&runtime, &page);

    chat.refresh_presence(&[ORG_PEER.to_owned()])
        .expect("presence refresh");

    assert_eq!(
        page.requests()[0].body,
        Some(json!([{"mri": format!("8:orgid:{ORG_PEER}")}, {"mri": ME}]))
    );
}

/// Captured answer shape for an Org peer (`sourceNetwork: Federated`), filed under the id the
/// Hub asked with.
#[test]
fn an_org_peer_answer_is_filed_under_the_objectid_the_hub_asked_with() {
    let runtime = runtime();
    let page = PresencePage::answering(
        200,
        json!([{
            "mri": format!("8:orgid:{ORG_PEER}"),
            "presence": {"sourceNetwork": "Federated", "availability": "Available", "activity": "Available", "capabilities": []},
            "etagMatch": false,
            "status": 20000
        }]),
    );
    let chat = personal_chat(&runtime, &page);

    chat.refresh_presence(&[ORG_PEER.to_owned()])
        .expect("presence refresh");

    assert_eq!(
        chat.take_direct_presence(),
        Some((ORG_PEER.to_owned(), Some(PresenceStatus::Available)))
    );
}

/// Live 2026-12-10 ~19:30: without a consumer client type Teams answers 400 «Unexpected Network
/// for Consumer client. Consumer client type header must not be empty». The Teams web page's own
/// `getpresence` carries `x-ms-client-consumer-type: teams4life` and `x-ms-client-type: cdlworker`.
#[test]
fn getpresence_carries_the_consumer_client_type_headers() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([]));
    let chat = personal_chat(&runtime, &page);

    chat.refresh_presence(&[ADA.to_owned()])
        .expect("presence refresh");

    let headers = &page.requests()[0].headers;
    assert_eq!(
        (
            header(headers, "x-ms-client-consumer-type"),
            header(headers, "x-ms-client-type")
        ),
        (Some("teams4life"), Some("cdlworker"))
    );
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

/// Wait for the answer of a begun **Presence** choice.
fn answered(presence: &mut impl PresenceProvider) -> (u64, Result<(), xbabel_core::ProviderError>) {
    for _ in 0..500 {
        if let Some(answer) = presence.take_presence_choice() {
            return answer;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("no answer to the Presence choice");
}

#[test]
fn a_presence_choice_is_written_to_the_consumer_service_and_becomes_the_own_presence() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!({}));
    let mut presence = personal_chat(&runtime, &page).presence();
    assert!(presence.accepts_presence_choice());

    presence.begin_presence_choice(PresenceStatus::Busy, 7);

    assert_eq!(answered(&mut presence), (7, Ok(())));
    assert_eq!(presence.current_presence(), Ok(PresenceStatus::Busy));
    let requests = page.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Put);
    assert_eq!(
        requests[0].url,
        "https://teams.live.com/ups/global/v1/me/forceavailability/"
    );
    assert_eq!(requests[0].body, Some(json!({"availability": "Busy"})));
    assert!(
        requests[0].headers.iter().all(|(name, _)| {
            let name = name.to_ascii_lowercase();
            !["authorization", "cookie", "token", "skype"]
                .iter()
                .any(|secret| name.contains(secret))
        }),
        "no token or cookie leaves Rust; the page adds them"
    );
}

#[test]
fn a_refused_presence_choice_keeps_the_own_presence() {
    let runtime = runtime();
    let page = PresencePage::answering(200, json!([entry(ME, "Available")]));
    let chat = personal_chat(&runtime, &page);
    chat.refresh_presence(&[]).expect("own presence");
    let mut presence = chat.presence();
    *page.answer.lock().unwrap() = (403, json!({}));

    presence.begin_presence_choice(PresenceStatus::Away, 8);

    let (sequence, answer) = answered(&mut presence);
    assert_eq!(sequence, 8);
    assert!(answer.is_err());
    assert_eq!(presence.current_presence(), Ok(PresenceStatus::Available));
}

#[test]
fn a_personal_account_without_a_live_page_accepts_no_presence_choice() {
    let chat = TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    assert!(!chat.presence().accepts_presence_choice());
}
