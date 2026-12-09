//! Org archive walk in the background: the **Provider** follows `backwardLink` pages of a
//! recorded `ChatListing` off the caller and returns their rows as one result (ADR-0033).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ArchiveWalk, ArchiveWalkReach, ChatProvider, ConversationSummary};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

#[derive(Clone)]
struct Recorded {
    answers: Arc<Mutex<VecDeque<(u16, Value)>>>,
    urls: Arc<Mutex<Vec<String>>>,
}

impl Recorded {
    fn new(answers: Vec<(u16, Value)>) -> Self {
        Self {
            answers: Arc::new(Mutex::new(answers.into())),
            urls: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn urls(&self) -> Vec<String> {
        self.urls.lock().expect("urls").clone()
    }
}

impl MessageTransport for Recorded {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.urls.lock().expect("urls").push(request.url.clone());
        let (status, body) = self
            .answers
            .lock()
            .expect("answers")
            .pop_front()
            .unwrap_or((500, json!({"error": "no recorded answer"})));
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

fn listing_page(id: &str, title: &str, backward_link: Option<&str>) -> (u16, Value) {
    let mut body = json!({
        "conversations": [{
            "id": id,
            "threadProperties": { "productThreadType": "OneToOneChat", "topic": title },
            "properties": { "alerts": "0" },
            "lastMessage": { "content": "hello", "imdisplayname": title }
        }],
        "_metadata": {}
    });
    if let Some(link) = backward_link {
        body["_metadata"]["backwardLink"] = json!(link);
    }
    (200, body)
}

fn empty_profiles() -> (u16, Value) {
    (200, json!({"value": []}))
}

/// Page 1 plus two older `backwardLink` pages.
fn three_page_listing() -> Recorded {
    Recorded::new(vec![
        listing_page(
            "19:p1_me@unq.gbl.spaces",
            "Page One",
            Some("https://chatsvc.test/page-2"),
        ),
        empty_profiles(),
        listing_page(
            "19:p2_me@unq.gbl.spaces",
            "Page Two",
            Some("https://chatsvc.test/page-3"),
        ),
        empty_profiles(),
        listing_page("19:p3_me@unq.gbl.spaces", "Page Three", None),
        empty_profiles(),
    ])
}

fn connected(runtime: &tokio::runtime::Runtime, recorded: &Recorded) -> TeamsOrgLibraryChat {
    runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            recorded.clone(),
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page")
}

fn taken_walk(provider: &TeamsOrgLibraryChat) -> ArchiveWalk {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(walked) = provider.take_background_archive_walk() {
            return walked;
        }
        assert!(Instant::now() < deadline, "background walk never finished");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn titles(rows: &[ConversationSummary]) -> Vec<&str> {
    rows.iter().map(|row| row.title.as_str()).collect()
}

#[test]
fn org_background_walk_returns_every_older_page_as_one_result() {
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    let recorded = three_page_listing();
    let provider = connected(&runtime, &recorded);

    assert!(provider.begin_background_archive_walk(ArchiveWalkReach::EveryPage));
    let walked = taken_walk(&provider);

    assert!(walked.failed.is_none());
    assert_eq!(titles(&walked.rows), ["Page Two", "Page Three"]);
    assert!(!provider.has_older_conversations());
    let urls = recorded.urls();
    assert!(urls.iter().any(|url| url == "https://chatsvc.test/page-2"));
    assert!(urls.iter().any(|url| url == "https://chatsvc.test/page-3"));
}

#[test]
fn org_background_walk_keeps_the_pages_before_a_failed_page() {
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    let recorded = Recorded::new(vec![
        listing_page(
            "19:p1_me@unq.gbl.spaces",
            "Page One",
            Some("https://chatsvc.test/page-2"),
        ),
        empty_profiles(),
        listing_page(
            "19:p2_me@unq.gbl.spaces",
            "Page Two",
            Some("https://chatsvc.test/page-3"),
        ),
        empty_profiles(),
        (500, json!({"error": "page three failed"})),
    ]);
    let provider = connected(&runtime, &recorded);

    assert!(provider.begin_background_archive_walk(ArchiveWalkReach::EveryPage));
    let walked = taken_walk(&provider);

    assert_eq!(titles(&walked.rows), ["Page Two"]);
    assert!(walked.failed.is_some());
}
