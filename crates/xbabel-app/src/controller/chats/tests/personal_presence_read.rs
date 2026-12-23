//! A Personal **Account** in the **Hub**: **Presence** of the other **Participant** on a 1:1 row
//! (consumer `getpresence`) and mark-read when a Personal **Conversation** opens.
//!
//! The Personal Provider is the real `TeamsPersonalLibraryChat` over a scripted page fetch.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xbabel_core::PresenceStatus;
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};
use xbabel_teams::teams_engine::chatsvc;
use xbabel_teams::teams_engine::session::{ApiResponse, Request};

use super::*;

const ME: &str = "8:live:joe";
const ADA: &str = "8:live:ada";
const ADA_CHAT: &str = "19:ada_joe@unq.gbl.spaces";
const BOB: &str = "8:live:bob";
const BOB_ORG: &str = "8:orgid:3f2c1e5a-0b7d-4c1e-9a55-2d0c6f1b7e42";
const BOB_CHAT: &str = "19:bob_joe@unq.gbl.spaces";
const GETPRESENCE: &str = "https://teams.live.com/ups/global/v1/presence/getpresence/";

const ADA_ARRIVAL: &str = "1765360000200";
const ADA_HORIZON_PUT: &str = "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/19%3Aada_joe%40unq.gbl.spaces/properties?name=consumptionhorizon";

/// Scripted `teams.live.com` page: two 1:1 **Conversation**s (Ada's with one unread message
/// until a read horizon reaches it), and a `getpresence` that answers every asked MRI with the
/// availability the test sets. Ada's row may carry `hidden: true`; a show-again PUT does not
/// change that (live 2026-12-10: Teams answered 200 and kept `hidden: true`).
#[derive(Clone)]
struct PersonalPage {
    availability: Arc<Mutex<&'static str>>,
    ada_unread: Arc<Mutex<u32>>,
    ada_hidden: Arc<Mutex<bool>>,
    presence_http_status: Arc<Mutex<u16>>,
    bob_mri: Arc<Mutex<&'static str>>,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl PersonalPage {
    fn available() -> Self {
        Self {
            availability: Arc::new(Mutex::new("Available")),
            ada_unread: Arc::new(Mutex::new(1)),
            ada_hidden: Arc::new(Mutex::new(false)),
            presence_http_status: Arc::new(Mutex::new(200)),
            bob_mri: Arc::new(Mutex::new(BOB)),
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Teams keeps Ada's 1:1 `hidden: true`, read or not; the Teams web client still lists it.
    fn ada_hidden_in_teams() -> Self {
        let page = Self::available();
        *page.ada_hidden.lock().unwrap() = true;
        page
    }

    /// Teams refuses every `getpresence` (live 2026-12-10: HTTP 400).
    fn refusing_presence() -> Self {
        let page = Self::available();
        *page.presence_http_status.lock().unwrap() = 400;
        page
    }

    /// Bob is an Org user (`8:orgid:<guid>`) in a Personal 1:1.
    fn bob_from_org() -> Self {
        let page = Self::available();
        *page.bob_mri.lock().unwrap() = BOB_ORG;
        page
    }

    fn set_availability(&self, availability: &'static str) {
        *self.availability.lock().unwrap() = availability;
    }

    fn getpresence_bodies(&self) -> Vec<serde_json::Value> {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.url == GETPRESENCE)
            .filter_map(|request| request.body.clone())
            .collect()
    }

    fn presence_answer(&self, request: &Request) -> serde_json::Value {
        let availability = *self.availability.lock().unwrap();
        let entries: Vec<serde_json::Value> = request
            .body
            .as_ref()
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|asked| asked.get("mri").cloned())
            .map(|mri| {
                serde_json::json!({
                    "mri": mri,
                    "presence": {"availability": availability, "activity": availability},
                    "etagMatch": false
                })
            })
            .collect();
        serde_json::Value::Array(entries)
    }
}

fn direct_row(id: &str, peer: &str, name: &str, unread: u32, hidden: bool) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "isOneOnOne": true,
        "title": "",
        "hidden": hidden,
        "isRead": unread == 0,
        "unreadCount": unread,
        "isLastMessageFromMe": false,
        "lastMessage": {"content": "hi", "from": peer, "imdisplayname": name},
        "members": [{"mri": peer, "friendlyName": name}, {"mri": ME, "friendlyName": "Joe"}]
    })
}

impl chatsvc::messages::MessageTransport for PersonalPage {
    async fn send(&self, request: Request) -> chatsvc::Result<ApiResponse> {
        self.requests.lock().unwrap().push(request.clone());
        let status = if request.url == GETPRESENCE {
            *self.presence_http_status.lock().unwrap()
        } else {
            200
        };
        let body = if request.url == GETPRESENCE {
            self.presence_answer(&request)
        } else if request.url == ADA_HORIZON_PUT {
            let horizon = request.body.as_ref().and_then(|body| {
                body.get("consumptionhorizon")
                    .and_then(serde_json::Value::as_str)
            });
            if horizon.is_some_and(|horizon| horizon.starts_with(&format!("{ADA_ARRIVAL};"))) {
                *self.ada_unread.lock().unwrap() = 0;
            }
            serde_json::Value::Null
        } else if request.url.contains("/api/csa/") {
            let ada_unread = *self.ada_unread.lock().unwrap();
            let ada_hidden = *self.ada_hidden.lock().unwrap();
            serde_json::json!({
                "chats": [
                    direct_row(ADA_CHAT, ADA, "Ada", ada_unread, ada_hidden),
                    direct_row(BOB_CHAT, *self.bob_mri.lock().unwrap(), "Bob", 0, false)
                ],
                "teams": [],
                "metadata": {"syncToken": "x"}
            })
        } else {
            serde_json::json!({"messages": [{
                "id": ADA_ARRIVAL, "content": "hi", "messagetype": "Text", "imdisplayname": "Ada"
            }]})
        };
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
}

fn hub_with_live_personal(
    runtime: &tokio::runtime::Runtime,
    page: &PersonalPage,
) -> (HubController, AccountId) {
    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    hub.apply_personal_library_chat(
        TeamsPersonalLibraryChat::connected(personal.clone(), Vec::new())
            .with_my_user_id(ME)
            .with_live_page_fetch(
                runtime.handle().clone(),
                Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
            ),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    (hub, personal)
}

/// Ask for due **Presence** and take the background answer (the tick does both).
fn refresh_presence_at(hub: &mut HubController, clock: i64) {
    hub.set_presence_clock(clock);
    hub.request_missing_direct_presence();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !hub.apply_background_direct_presence() {
        assert!(Instant::now() < deadline, "no Personal Presence arrived");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn row_presence(hub: &HubController, conversation_id: &str) -> Option<PresenceStatus> {
    hub.chat_list_rows()
        .into_iter()
        .find(|row| row.conversation_id == conversation_id)
        .expect("Personal 1:1 row")
        .presence
}

#[test]
fn a_personal_direct_row_shows_the_participant_presence_and_follows_a_later_refresh() {
    let runtime = runtime();
    let page = PersonalPage::available();
    let (mut hub, _personal) = hub_with_live_personal(&runtime, &page);

    refresh_presence_at(&mut hub, 1_000);
    assert_eq!(
        row_presence(&hub, ADA_CHAT),
        Some(PresenceStatus::Available)
    );

    page.set_availability("Busy");
    refresh_presence_at(&mut hub, 1_061);
    assert_eq!(row_presence(&hub, ADA_CHAT), Some(PresenceStatus::Busy));
}

#[test]
fn one_presence_refresh_asks_for_every_visible_personal_direct_in_one_getpresence() {
    let runtime = runtime();
    let page = PersonalPage::available();
    let (mut hub, _personal) = hub_with_live_personal(&runtime, &page);

    refresh_presence_at(&mut hub, 1_000);

    assert_eq!(
        page.getpresence_bodies(),
        vec![serde_json::json!([{"mri": ADA}, {"mri": BOB}, {"mri": ME}])]
    );
    assert_eq!(
        row_presence(&hub, BOB_CHAT),
        Some(PresenceStatus::Available)
    );
}

#[test]
fn the_personal_account_presence_comes_from_the_same_getpresence() {
    let runtime = runtime();
    let page = PersonalPage::available();
    page.set_availability("Busy");
    let (mut hub, personal) = hub_with_live_personal(&runtime, &page);

    refresh_presence_at(&mut hub, 1_000);

    assert_eq!(
        hub.presence_from_provider(&personal),
        Ok(PresenceStatus::Busy)
    );
}

fn row_unread(hub: &HubController, conversation_id: &str) -> u32 {
    hub.chat_list_rows()
        .into_iter()
        .find(|row| row.conversation_id == conversation_id)
        .expect("Personal 1:1 row")
        .unread_count
}

#[test]
fn opening_a_personal_conversation_marks_it_read_and_the_row_stays_read_after_a_refresh() {
    let runtime = runtime();
    let page = PersonalPage::available();
    let (mut hub, _personal) = hub_with_live_personal(&runtime, &page);
    assert_eq!(row_unread(&hub, ADA_CHAT), 1);

    hub.open_conversation(ADA_CHAT)
        .expect("open the Personal 1:1");
    hub.settle_open_history();
    hub.refresh_live_inbox();

    assert_eq!(
        row_unread(&hub, ADA_CHAT),
        0,
        "the next listing carries the new read horizon"
    );
}

fn listed(hub: &HubController, conversation_id: &str) -> bool {
    hub.chat_list_rows()
        .into_iter()
        .any(|row| row.conversation_id == conversation_id)
}

#[test]
fn a_personal_conversation_teams_marks_hidden_stays_in_the_list_after_it_is_read_in_the_hub() {
    let runtime = runtime();
    let page = PersonalPage::ada_hidden_in_teams();
    let (mut hub, _personal) = hub_with_live_personal(&runtime, &page);

    hub.open_conversation(ADA_CHAT)
        .expect("open the Personal 1:1");
    hub.refresh_live_inbox();

    assert!(
        listed(&hub, ADA_CHAT),
        "Teams web lists a read `hidden: true` 1:1, so the Hub keeps Ada's 1:1"
    );
}

fn show_again_puts(page: &PersonalPage) -> usize {
    page.requests
        .lock()
        .unwrap()
        .iter()
        .filter(|request| {
            request.url.ends_with("name=unpinnedTime")
                || request.url.ends_with("name=historyHiddenTime")
        })
        .count()
}

#[test]
fn opening_a_personal_conversation_teams_marks_hidden_sends_no_show_again_request() {
    let runtime = runtime();
    let page = PersonalPage::ada_hidden_in_teams();
    let (mut hub, _personal) = hub_with_live_personal(&runtime, &page);

    hub.open_conversation(ADA_CHAT)
        .expect("open the Personal 1:1");

    assert_eq!(
        show_again_puts(&page),
        0,
        "Teams ignores the show-again PUT on Personal; it only spends the chatsvc write budget"
    );
}

/// Run the presence ask at `clock` again and again for `window`, as the one-second tick would
/// once the last background request has finished; return how many `getpresence` went out.
fn getpresence_posts_while_asking(
    hub: &mut HubController,
    page: &PersonalPage,
    clock: i64,
    window: Duration,
) -> usize {
    hub.set_presence_clock(clock);
    let until = Instant::now() + window;
    while Instant::now() < until {
        hub.request_missing_direct_presence();
        hub.apply_background_direct_presence();
        std::thread::sleep(Duration::from_millis(10));
    }
    page.getpresence_bodies().len()
}

#[test]
fn a_refused_personal_presence_request_is_asked_again_only_after_a_minute() {
    let runtime = runtime();
    let page = PersonalPage::refusing_presence();
    let (mut hub, _personal) = hub_with_live_personal(&runtime, &page);

    let first_second =
        getpresence_posts_while_asking(&mut hub, &page, 1_000, Duration::from_millis(300));
    let next_seconds =
        getpresence_posts_while_asking(&mut hub, &page, 1_059, Duration::from_millis(300));
    let a_minute_later =
        getpresence_posts_while_asking(&mut hub, &page, 1_060, Duration::from_millis(300));

    assert_eq!(
        (first_second, next_seconds, a_minute_later),
        (1, 1, 2),
        "a refused getpresence waits the 60 s presence cadence before it is asked again"
    );
}

/// Capture 2026-12-10 16:47–16:53: the consumer `getpresence` answers an Org peer as
/// `8:orgid:<guid>`; the Hub keys that peer by the bare objectId.
#[test]
fn a_personal_direct_row_with_an_org_peer_shows_its_presence() {
    let runtime = runtime();
    let page = PersonalPage::bob_from_org();
    let (mut hub, _personal) = hub_with_live_personal(&runtime, &page);

    refresh_presence_at(&mut hub, 1_000);

    assert_eq!(
        row_presence(&hub, BOB_CHAT),
        Some(PresenceStatus::Available)
    );
}

#[test]
fn a_refused_getpresence_leaves_the_mark_of_a_personal_row() {
    let runtime = runtime();
    let page = PersonalPage::available();
    let (mut hub, _personal) = hub_with_live_personal(&runtime, &page);
    refresh_presence_at(&mut hub, 1_000);
    *page.presence_http_status.lock().unwrap() = 400;

    hub.set_presence_clock(1_061);
    hub.request_missing_direct_presence();
    let deadline = Instant::now() + Duration::from_secs(5);
    while page.getpresence_bodies().len() < 2 {
        assert!(Instant::now() < deadline, "no second getpresence went out");
        std::thread::sleep(Duration::from_millis(10));
    }
    // The answer is in once a further ask goes out: one getpresence runs at a time.
    while page.getpresence_bodies().len() < 3 {
        assert!(
            Instant::now() < deadline,
            "the refused getpresence never ended"
        );
        hub.set_presence_clock(hub.presence_clock + 61);
        hub.request_missing_direct_presence();
        std::thread::sleep(Duration::from_millis(10));
    }

    assert!(!hub.apply_background_direct_presence());
    assert_eq!(
        row_presence(&hub, ADA_CHAT),
        Some(PresenceStatus::Available)
    );
}

#[test]
fn a_personal_offline_without_a_device_takes_the_mark_and_leaves_the_own_presence() {
    let runtime = runtime();
    let page = PersonalPage::available();
    let (mut hub, personal) = hub_with_live_personal(&runtime, &page);
    refresh_presence_at(&mut hub, 1_000);

    page.set_availability("Offline");
    refresh_presence_at(&mut hub, 1_061);

    assert_eq!(row_presence(&hub, ADA_CHAT), None);
    assert_eq!(
        hub.presence_from_provider(&personal),
        Ok(PresenceStatus::Offline)
    );
}
