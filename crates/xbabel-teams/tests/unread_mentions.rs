//! Rows the Teams activity feed names for **Today** (today-mentions 01, 02). Made-up people, no
//! browser, no tokens on disk.

use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};

/// Answers the feed as told, and one Group in either list.
#[derive(Clone)]
struct Page {
    feed: Arc<Mutex<(u16, Vec<Value>, i64)>>,
    urls: Arc<Mutex<Vec<String>>>,
}

impl Page {
    fn new(status: u16, activities: Vec<Value>) -> Self {
        Self {
            feed: Arc::new(Mutex::new((status, activities, 0))),
            urls: Arc::default(),
        }
    }

    fn feed_urls(&self) -> Vec<String> {
        let urls = self.urls.lock().unwrap();
        let feed = urls.iter().filter(|url| url.contains("notifications"));
        feed.cloned().collect()
    }
}

impl MessageTransport for Page {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.urls.lock().unwrap().push(request.url.clone());
        let (feed_status, activities, all_read_ms) = self.feed.lock().unwrap().clone();
        let (status, body) = if request.url.contains("48%3Anotifications/messages") {
            (feed_status, json!({ "messages": activities }))
        } else if request.url.contains("48%3Anotifications") {
            let bookmark = format!("{all_read_ms};{all_read_ms};0");
            let properties = json!({ "consumptionHorizonBookmark": bookmark });
            (feed_status, json!({ "properties": properties }))
        } else {
            let group = json!({
                "id": "19:ops@thread.v2",
                "title": "Ops",
                "chatType": "group",
                "threadProperties": { "productThreadType": "Chat", "topic": "Ops" },
                "properties": { "alerts": "0" },
                "lastMessage": { "content": "hello", "originalarrivaltime": "2026-05-10T09:00:00Z" }
            });
            (
                200,
                json!({ "conversations": [group], "chats": [], "_metadata": {}, "value": [] }),
            )
        };
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

fn activity(kind: &str, subtype: &str, thread: &str, read: bool) -> Value {
    json!({
        "id": format!("{kind}-{subtype}-{thread}"),
        "version": "100",
        "properties": {
            "isread": read.to_string(),
            "activity": {
                "activityType": kind, "activitySubtype": subtype, "sourceThreadId": thread,
                "activityTimestamp": "100", "sourceUserImDisplayName": "Ada Example"
            }
        }
    })
}

async fn org_on(page: &Page) -> TeamsOrgLibraryChat {
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        page.clone(),
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("first Org page");
    provider.follow_activity_feed().await;
    provider
}

#[tokio::test]
async fn a_mention_of_the_user_as_a_person_or_through_a_tag_names_the_row() {
    let page = Page::new(
        200,
        vec![
            activity("mention", "person", "19:a@thread.tacv2;messageid=7", false),
            activity("mentionInCommunity", "tag", "19:b@thread.tacv2", false),
            activity("mentionInChat", "Person", "19:c@thread.v2", false),
            activity("mention", "channel", "19:d@thread.tacv2", false),
            activity("mention", "team", "19:e@thread.tacv2", false),
            activity("mentionInChat", "everyone", "19:f@thread.v2", false),
            activity("reactionInChat", "heart", "19:g@thread.v2", false),
            activity("mention", "person", "", false),
        ],
    );
    assert_eq!(
        org_on(&page).await.mentioned_rows(),
        ["19:a@thread.tacv2", "19:b@thread.tacv2", "19:c@thread.v2"]
    );
}

#[tokio::test]
async fn a_reply_names_the_row_once() {
    let page = Page::new(
        200,
        vec![
            activity("reply", "", "19:a@thread.tacv2", false),
            activity("replyToReply", "", "19:b@thread.tacv2", false),
            activity("mention", "person", "19:a@thread.tacv2", false),
        ],
    );
    assert_eq!(
        org_on(&page).await.mentioned_rows(),
        ["19:a@thread.tacv2", "19:b@thread.tacv2"]
    );
}

#[tokio::test]
async fn an_activity_that_is_read_names_no_row() {
    let page = Page::new(200, vec![activity("reply", "", "19:a@thread.tacv2", true)]);
    assert!(org_on(&page).await.mentioned_rows().is_empty());

    // «Mark all as read» moves a bookmark past the activity and leaves its own flag alone.
    let page = Page::new(200, vec![activity("reply", "", "19:a@thread.tacv2", false)]);
    page.feed.lock().unwrap().2 = 100;
    assert!(org_on(&page).await.mentioned_rows().is_empty());
}

#[tokio::test]
async fn a_feed_that_fails_names_no_row_and_the_list_still_loads() {
    for status in [404, 500] {
        let page = Page::new(
            status,
            vec![activity("reply", "", "19:a@thread.tacv2", false)],
        );
        let provider = org_on(&page).await;
        assert!(provider.mentioned_rows().is_empty(), "{status}");
        assert_eq!(provider.conversation_list().expect("list").len(), 1);
        assert_eq!(provider.conversation_list_error(), None);
    }
}

#[test]
fn a_list_refresh_reads_the_feed_once_more() {
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    let page = Page::new(200, Vec::new());
    let provider = runtime.block_on(org_on(&page));
    let before = page.feed_urls().len();
    page.feed.lock().unwrap().1 = vec![activity("reply", "", "19:a@thread.tacv2", false)];

    provider.refresh_newest_conversations().expect("refresh");

    assert_eq!(provider.mentioned_rows(), ["19:a@thread.tacv2"]);
    assert_eq!(page.feed_urls().len(), before * 2);
}

#[test]
fn a_personal_group_with_a_mention_is_named_from_the_consumer_feed() {
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    let page = Page::new(
        200,
        vec![activity(
            "mentionInChat",
            "person",
            "19:trip@thread.v2",
            false,
        )],
    );
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(
                runtime.handle().clone(),
                Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
            );

    provider.list_conversations().expect("list");

    assert_eq!(provider.mentioned_rows(), ["19:trip@thread.v2"]);
    let feed =
        "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/48%3Anotifications";
    let asked = page.feed_urls();
    assert_eq!(asked[0], feed);
    assert!(asked[1].starts_with(&format!("{feed}/messages?")));
    assert_eq!(asked.len(), 2);

    // A failed feed forgets the rows and keeps the list.
    page.feed.lock().unwrap().0 = 500;
    provider.list_conversations().expect("list");
    assert!(provider.mentioned_rows().is_empty());
}
