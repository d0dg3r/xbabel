//! Org Conversation paging and Direct profile email — no browser, no tokens on disk.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

const FIRST_PAGE_URL: &str = "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/conversations?view=msnp24Equivalent&pageSize=50";

struct Script {
    answers: Mutex<VecDeque<(u16, Value)>>,
    requests: Mutex<Vec<Request>>,
}

impl Script {
    fn new(answers: Vec<(u16, Value)>) -> Self {
        Self {
            answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
        }
    }

    fn urls(&self) -> Vec<String> {
        self.requests
            .lock()
            .expect("requests")
            .iter()
            .map(|request| request.url.clone())
            .collect()
    }
}

#[derive(Clone)]
struct SharedScript(Arc<Script>);

impl SharedScript {
    fn new(answers: Vec<(u16, Value)>) -> Self {
        Self(Arc::new(Script::new(answers)))
    }

    fn urls(&self) -> Vec<String> {
        self.0.urls()
    }

    fn bodies(&self) -> Vec<Value> {
        self.0
            .requests
            .lock()
            .expect("requests")
            .iter()
            .filter_map(|request| request.body.clone())
            .collect()
    }
}

impl MessageTransport for SharedScript {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.0.requests.lock().expect("requests").push(request);
        let (status, body) = self
            .0
            .answers
            .lock()
            .expect("answers")
            .pop_front()
            .unwrap_or((500, json!({"error": "no scripted answer"})));
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

fn direct(id: &str, title: &str) -> Value {
    json!({
        "id": id,
        "threadProperties": {
            "productThreadType": "OneToOneChat",
            "topic": title
        },
        "properties": { "alerts": "0" },
        "lastMessage": { "content": "hello", "imdisplayname": title }
    })
}

#[tokio::test]
async fn org_sync_offers_an_older_page_without_fetching_it() {
    let transport = SharedScript::new(vec![(
        200,
        json!({
            "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
            "_metadata": { "backwardLink": "https://chatsvc.test/older" }
        }),
    )]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert!(provider.has_conversation_page(2));
    assert_eq!(transport.urls(), vec![FIRST_PAGE_URL]);
}

#[test]
fn org_load_more_follows_the_backward_link() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": { "backwardLink": "https://chatsvc.test/older" }
            }),
        ),
        (
            200,
            json!({
                "conversations": [direct("19:grace_me@unq.gbl.spaces", "Grace Hopper")],
                "_metadata": {}
            }),
        ),
    ]);

    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport.clone(),
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    let older = provider.list_conversation_page(2).expect("older Org page");
    assert_eq!(older.len(), 1);
    assert_eq!(older[0].id, "19:grace_me@unq.gbl.spaces");
    assert_eq!(older[0].title, "Grace Hopper");
    let listed = provider.list_conversations().expect("page 1 stays");
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert_eq!(
        transport.urls(),
        vec![FIRST_PAGE_URL, "https://chatsvc.test/older"]
    );
}

fn linked_page(id: &str, title: &str, next: Option<&str>) -> (u16, Value) {
    let mut body = json!({
        "conversations": [direct(id, title)],
        "_metadata": {}
    });
    if let Some(next) = next {
        body["_metadata"]["backwardLink"] = json!(next);
    }
    (200, body)
}

#[test]
fn org_paging_stops_after_five_pages() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        linked_page(
            "19:p1_me@unq.gbl.spaces",
            "Page One",
            Some("https://chatsvc.test/page-2"),
        ),
        linked_page(
            "19:p2_me@unq.gbl.spaces",
            "Page Two",
            Some("https://chatsvc.test/page-3"),
        ),
        linked_page(
            "19:p3_me@unq.gbl.spaces",
            "Page Three",
            Some("https://chatsvc.test/page-4"),
        ),
        linked_page(
            "19:p4_me@unq.gbl.spaces",
            "Page Four",
            Some("https://chatsvc.test/page-5"),
        ),
        linked_page(
            "19:p5_me@unq.gbl.spaces",
            "Page Five",
            Some("https://chatsvc.test/page-6"),
        ),
        linked_page("19:p6_me@unq.gbl.spaces", "Page Six", None),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport.clone(),
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    for page in 2..=5 {
        provider
            .list_conversation_page(page)
            .unwrap_or_else(|_| panic!("Org page {page}"));
    }

    assert!(!provider.has_conversation_page(6));
    assert!(provider.list_conversation_page(6).is_err());
    assert!(
        !transport
            .urls()
            .iter()
            .any(|url| url == "https://chatsvc.test/page-6")
    );
}

#[test]
fn org_paging_stops_when_there_is_no_older_link() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![(
        200,
        json!({
            "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
            "_metadata": {}
        }),
    )]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport.clone(),
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    assert!(!provider.has_conversation_page(2));
    assert!(provider.list_conversation_page(2).is_err());
    let listed = provider.list_conversations().expect("page 1 stays");
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert_eq!(transport.urls(), vec![FIRST_PAGE_URL]);
}

fn direct_with_member(id: &str, title: &str, member_id: &str) -> Value {
    json!({
        "id": id,
        "threadProperties": {
            "productThreadType": "OneToOneChat",
            "topic": title
        },
        "properties": { "alerts": "0" },
        "lastMessage": { "content": "hello", "imdisplayname": title },
        "members": [{ "id": member_id }]
    })
}

#[tokio::test]
async fn org_direct_email_comes_from_the_profile_batch() {
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct_with_member(
                    "19:ada_me@unq.gbl.spaces",
                    "Ada Lovelace",
                    "8:orgid:ada-guid"
                )],
                "_metadata": {}
            }),
        ),
        (
            200,
            json!({"value": [{
                "mri": "8:orgid:ada-guid",
                "objectId": "ada-guid",
                "displayName": "Ada Lovelace",
                "email": "ada@example.com"
            }]}),
        ),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(
        listed[0].direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
}

#[tokio::test]
async fn org_missing_profile_leaves_the_direct_email_empty() {
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct_with_member(
                    "19:ada_me@unq.gbl.spaces",
                    "Ada Lovelace",
                    "8:orgid:ada-guid"
                )],
                "_metadata": {}
            }),
        ),
        (200, json!({"value": []})),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "me",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert_eq!(listed[0].direct_participant_email, None);
    assert_ne!(listed[0].title, "8:orgid:ada-guid");
    assert_eq!(provider.conversation_list_error(), None);
}

#[tokio::test]
async fn org_profile_batch_excludes_the_signed_in_account_mri() {
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "threadProperties": {
                        "productThreadType": "OneToOneChat",
                        "topic": "Ada Lovelace"
                    },
                    "properties": { "alerts": "0" },
                    "lastMessage": { "content": "hello", "imdisplayname": "Ada Lovelace" },
                    "members": [
                        { "id": "8:orgid:me" },
                        { "id": "8:orgid:ada-guid" }
                    ]
                }],
                "_metadata": {}
            }),
        ),
        (
            200,
            json!({"value": [
                {
                    "mri": "8:orgid:me",
                    "objectId": "me",
                    "email": "joe@example.com"
                },
                {
                    "mri": "8:orgid:ada-guid",
                    "objectId": "ada-guid",
                    "email": "ada@example.com"
                }
            ]}),
        ),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "me",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(
        listed[0].direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
    let bodies = transport.bodies();
    assert_eq!(bodies, vec![json!(["8:orgid:ada-guid"])]);
}

#[tokio::test]
async fn org_profile_batch_failure_keeps_the_listed_direct() {
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct_with_member(
                    "19:ada_me@unq.gbl.spaces",
                    "Ada Lovelace",
                    "8:orgid:ada-guid"
                )],
                "_metadata": {}
            }),
        ),
        (500, json!({"error": "profiles down"})),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "me",
    )
    .await
    .expect("listed Direct stays when the profile batch fails");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert_eq!(listed[0].direct_participant_email, None);
    let error = provider
        .conversation_list_error()
        .expect("failed profile batch surfaces an error");
    assert!(error.contains("500"), "{error}");
}

#[test]
fn org_older_page_failure_keeps_the_first_page() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": { "backwardLink": "https://chatsvc.test/older" }
            }),
        ),
        (500, json!({"error": "page down"})),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    assert!(provider.list_conversation_page(2).is_err());
    let listed = provider.list_conversations().expect("page 1 stays");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].title, "Ada Lovelace");
}

#[test]
fn org_older_page_sets_the_direct_participant_email() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": { "backwardLink": "https://chatsvc.test/older" }
            }),
        ),
        (
            200,
            json!({
                "conversations": [direct_with_member(
                    "19:grace_me@unq.gbl.spaces",
                    "Grace Hopper",
                    "8:orgid:grace-guid"
                )],
                "_metadata": {}
            }),
        ),
        (
            200,
            json!({"value": [{
                "mri": "8:orgid:grace-guid",
                "objectId": "grace-guid",
                "email": "grace@example.com"
            }]}),
        ),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    let older = provider.list_conversation_page(2).expect("older Org page");
    assert_eq!(
        older[0].direct_participant_email.as_deref(),
        Some("grace@example.com")
    );
    assert_eq!(
        provider.list_conversations().expect("page 1")[0].direct_participant_email,
        None
    );
}

#[test]
fn org_older_page_leaves_meeting_chats_out_of_the_conversation_list() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        linked_page(
            "19:ada_me@unq.gbl.spaces",
            "Ada Lovelace",
            Some("https://chatsvc.test/older"),
        ),
        (
            200,
            json!({
                "conversations": [
                    {
                        "id": "19:meet@thread.v2",
                        "threadProperties": {
                            "productThreadType": "Meeting",
                            "topic": "Sprint"
                        },
                        "properties": { "alerts": "1" },
                        "lastMessage": { "content": "notes" }
                    },
                    direct("19:grace_me@unq.gbl.spaces", "Grace Hopper")
                ],
                "_metadata": {}
            }),
        ),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");
    let older = provider.list_conversation_page(2).expect("older Org page");
    assert_eq!(older.len(), 1);
    assert_eq!(older[0].id, "19:grace_me@unq.gbl.spaces");
}

#[test]
fn org_older_page_keeps_channels_on_their_own_list() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        linked_page(
            "19:ada_me@unq.gbl.spaces",
            "Ada Lovelace",
            Some("https://chatsvc.test/older"),
        ),
        (
            200,
            json!({
                "conversations": [
                    {
                        "id": "19:channel-general@thread.tacv2",
                        "threadProperties": { "threadType": "topic", "topic": "General" },
                        "properties": { "alerts": "3" },
                        "lastMessage": { "content": "stand-up notes" }
                    },
                    direct("19:grace_me@unq.gbl.spaces", "Grace Hopper")
                ],
                "_metadata": {}
            }),
        ),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");
    let older = provider.list_conversation_page(2).expect("older Org page");
    assert!(
        older
            .iter()
            .all(|row| row.id != "19:channel-general@thread.tacv2")
    );
    let channels = provider.list_channels().expect("Channel list");
    assert!(
        channels.is_empty(),
        "older pages must not add Channel rows, got {channels:?}"
    );
}

fn direct_roster(id: &str, title: &str, members: &[&str]) -> Value {
    json!({
        "id": id,
        "threadProperties": {
            "productThreadType": "OneToOneChat",
            "topic": title
        },
        "properties": { "alerts": "0" },
        "lastMessage": { "content": "hello", "imdisplayname": title },
        "members": members.iter().map(|member| json!({ "id": member })).collect::<Vec<_>>()
    })
}

#[test]
fn org_profile_batch_excludes_the_directory_identity_mri_on_every_page() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct_roster(
                    "19:ada_me@unq.gbl.spaces",
                    "Ada Lovelace",
                    &["8:orgid:signed-in-guid", "8:orgid:me"],
                )],
                "_metadata": { "backwardLink": "https://chatsvc.test/older" }
            }),
        ),
        (
            200,
            json!({"value": [
                {
                    "mri": "8:orgid:me",
                    "objectId": "me",
                    "email": "literal-me@example.com"
                },
                {
                    "mri": "8:orgid:signed-in-guid",
                    "objectId": "signed-in-guid",
                    "email": "joe@example.com"
                }
            ]}),
        ),
        (
            200,
            json!({
                "conversations": [direct_roster(
                    "19:grace_me@unq.gbl.spaces",
                    "Grace Hopper",
                    &["8:orgid:signed-in-guid", "8:orgid:grace-guid"],
                )],
                "_metadata": {}
            }),
        ),
        (
            200,
            json!({"value": [
                {
                    "mri": "8:orgid:grace-guid",
                    "objectId": "grace-guid",
                    "email": "grace@example.com"
                },
                {
                    "mri": "8:orgid:signed-in-guid",
                    "objectId": "signed-in-guid",
                    "email": "joe@example.com"
                }
            ]}),
        ),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport.clone(),
            AccountId("teams-org".into()),
            "emea",
            "signed-in-guid",
        ))
        .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(
        listed[0].direct_participant_email.as_deref(),
        Some("literal-me@example.com")
    );
    let older = provider.list_conversation_page(2).expect("older Org page");
    assert_eq!(
        older[0].direct_participant_email.as_deref(),
        Some("grace@example.com")
    );
    assert_eq!(
        transport.bodies(),
        vec![json!(["8:orgid:me"]), json!(["8:orgid:grace-guid"]),]
    );
}

#[test]
fn org_refresh_page_one_replaces_the_list_and_drops_a_stale_older_page() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": { "backwardLink": "https://chatsvc.test/older" }
            }),
        ),
        (
            200,
            json!({
                "conversations": [direct("19:grace_me@unq.gbl.spaces", "Grace Hopper")],
                "_metadata": {}
            }),
        ),
        (
            200,
            json!({
                "conversations": [],
                "_metadata": {}
            }),
        ),
    ]);

    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport.clone(),
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");
    provider.list_conversation_page(2).expect("older Org page");

    let refreshed = provider.list_conversation_page(1).expect("refresh page 1");
    assert!(refreshed.is_empty());
    assert!(
        provider
            .list_conversations()
            .expect("cached page 1")
            .is_empty()
    );
    assert!(!provider.has_conversation_page(2));
    assert_eq!(
        transport.urls(),
        vec![FIRST_PAGE_URL, "https://chatsvc.test/older", FIRST_PAGE_URL,]
    );
}
