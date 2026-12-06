//! Org Conversation paging and Direct profile email — no browser, no tokens on disk.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatLine, ChatProvider};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

const FIRST_PAGE_URL: &str = "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/conversations?view=msnp24Equivalent&pageSize=50";
const SHORT_PROFILE_URL: &str = "https://teams.cloud.microsoft/api/mt/emea/beta/users/fetchShortProfile?isMailAddress=false&enableGuest=true&includeIBBarredUsers=true&skypeTeamsInfo=true";

fn empty_short_profile() -> (u16, Value) {
    (200, json!({"value": []}))
}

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
async fn org_conversation_list_is_the_newest_page_before_load_more() {
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": { "backwardLink": "https://chatsvc.test/older" }
            }),
        ),
        empty_short_profile(),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("first Org page");

    let listed = provider
        .conversation_list()
        .expect("conversation list without a page number");

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, "19:ada_me@unq.gbl.spaces");
    assert_eq!(listed[0].title, "Ada Lovelace");
}

#[test]
fn org_load_more_returns_the_older_conversation_without_a_page_number() {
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
        empty_short_profile(),
        (
            200,
            json!({
                "conversations": [direct("19:grace_me@unq.gbl.spaces", "Grace Hopper")],
                "_metadata": {}
            }),
        ),
        empty_short_profile(),
    ]);

    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    let older = provider
        .load_more_conversations()
        .expect("load-more without a page number");

    assert_eq!(older.len(), 1);
    assert_eq!(older[0].id, "19:grace_me@unq.gbl.spaces");
    assert_eq!(older[0].title, "Grace Hopper");
}

#[test]
fn org_conversation_list_includes_the_older_conversation_after_load_more() {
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
        empty_short_profile(),
        (
            200,
            json!({
                "conversations": [direct("19:grace_me@unq.gbl.spaces", "Grace Hopper")],
                "_metadata": {}
            }),
        ),
        empty_short_profile(),
    ]);

    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");
    provider
        .load_more_conversations()
        .expect("load-more without a page number");

    let listed = provider
        .conversation_list()
        .expect("conversation list after load-more");

    assert_eq!(
        listed
            .iter()
            .map(|row| row.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace", "Grace Hopper"]
    );
}

#[test]
fn org_load_more_again_returns_the_next_older_conversation() {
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
        empty_short_profile(),
        linked_page(
            "19:grace_me@unq.gbl.spaces",
            "Grace Hopper",
            Some("https://chatsvc.test/oldest"),
        ),
        empty_short_profile(),
        linked_page("19:katherine_me@unq.gbl.spaces", "Katherine Johnson", None),
        empty_short_profile(),
    ]);

    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");
    provider.load_more_conversations().expect("first load-more");

    let next = provider
        .load_more_conversations()
        .expect("next load-more without a page number");

    assert_eq!(next.len(), 1);
    assert_eq!(next[0].id, "19:katherine_me@unq.gbl.spaces");
    assert_eq!(next[0].title, "Katherine Johnson");
}

#[test]
fn org_load_more_still_returns_a_page_past_the_old_five_page_cap() {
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
        empty_short_profile(),
        linked_page(
            "19:p2_me@unq.gbl.spaces",
            "Page Two",
            Some("https://chatsvc.test/page-3"),
        ),
        empty_short_profile(),
        linked_page(
            "19:p3_me@unq.gbl.spaces",
            "Page Three",
            Some("https://chatsvc.test/page-4"),
        ),
        empty_short_profile(),
        linked_page(
            "19:p4_me@unq.gbl.spaces",
            "Page Four",
            Some("https://chatsvc.test/page-5"),
        ),
        empty_short_profile(),
        linked_page(
            "19:p5_me@unq.gbl.spaces",
            "Page Five",
            Some("https://chatsvc.test/page-6"),
        ),
        empty_short_profile(),
        linked_page("19:p6_me@unq.gbl.spaces", "Page Six", None),
        empty_short_profile(),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    let mut sixth = Vec::new();
    for _ in 0..5 {
        sixth = provider
            .load_more_conversations()
            .expect("load-more without a page number");
    }

    assert_eq!(sixth.len(), 1);
    assert_eq!(sixth[0].id, "19:p6_me@unq.gbl.spaces");
    assert_eq!(sixth[0].title, "Page Six");
}

#[tokio::test]
async fn org_sync_offers_an_older_page_without_fetching_it() {
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": { "backwardLink": "https://chatsvc.test/older" }
            }),
        ),
        empty_short_profile(),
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
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert!(provider.has_older_conversations());
    assert_eq!(transport.urls(), vec![FIRST_PAGE_URL, SHORT_PROFILE_URL]);
}

#[tokio::test]
async fn org_reports_older_conversations_from_the_backward_link_without_a_page_number() {
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": { "backwardLink": "https://chatsvc.test/older" }
            }),
        ),
        empty_short_profile(),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("first Org page");

    assert!(provider.has_older_conversations());
    assert_eq!(transport.urls(), vec![FIRST_PAGE_URL, SHORT_PROFILE_URL]);
}

#[tokio::test]
async fn org_direct_without_members_keeps_the_other_id_from_the_thread() {
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:me-guid_ada-guid@unq.gbl.spaces", "Ada")],
            }),
        ),
        (200, json!([])),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me-guid",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed[0].direct_participant_id.as_deref(), Some("ada-guid"));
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
        empty_short_profile(),
        (
            200,
            json!({
                "conversations": [direct("19:grace_me@unq.gbl.spaces", "Grace Hopper")],
                "_metadata": {}
            }),
        ),
        empty_short_profile(),
    ]);

    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport.clone(),
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    let older = provider.load_more_conversations().expect("older Org page");
    assert_eq!(older.len(), 1);
    assert_eq!(older[0].id, "19:grace_me@unq.gbl.spaces");
    assert_eq!(older[0].title, "Grace Hopper");
    let listed = provider.list_conversations().expect("page 1 stays");
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert_eq!(
        transport.urls(),
        vec![
            FIRST_PAGE_URL,
            SHORT_PROFILE_URL,
            "https://chatsvc.test/older",
            SHORT_PROFILE_URL,
        ]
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
fn org_paging_follows_a_page_past_the_old_five_page_cap() {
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
        empty_short_profile(),
        linked_page(
            "19:p2_me@unq.gbl.spaces",
            "Page Two",
            Some("https://chatsvc.test/page-3"),
        ),
        empty_short_profile(),
        linked_page(
            "19:p3_me@unq.gbl.spaces",
            "Page Three",
            Some("https://chatsvc.test/page-4"),
        ),
        empty_short_profile(),
        linked_page(
            "19:p4_me@unq.gbl.spaces",
            "Page Four",
            Some("https://chatsvc.test/page-5"),
        ),
        empty_short_profile(),
        linked_page(
            "19:p5_me@unq.gbl.spaces",
            "Page Five",
            Some("https://chatsvc.test/page-6"),
        ),
        empty_short_profile(),
        linked_page("19:p6_me@unq.gbl.spaces", "Page Six", None),
        empty_short_profile(),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport.clone(),
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    for step in 2..=5 {
        provider
            .load_more_conversations()
            .unwrap_or_else(|_| panic!("Org older conversations {step}"));
    }

    let sixth = provider
        .load_more_conversations()
        .expect("Org conversations past the old cap");
    assert_eq!(sixth[0].title, "Page Six");
    assert!(
        transport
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
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": {}
            }),
        ),
        empty_short_profile(),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport.clone(),
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");

    assert!(!provider.has_older_conversations());
    assert!(
        provider
            .load_more_conversations()
            .expect("one-shot load-more")
            .is_empty()
    );
    let listed = provider.list_conversations().expect("page 1 stays");
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert_eq!(transport.urls(), vec![FIRST_PAGE_URL, SHORT_PROFILE_URL]);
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
async fn org_live_direct_keeps_the_short_profile_mail() {
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct_with_member(
                    "19:joe_me@unq.gbl.spaces",
                    "Jo Example",
                    "8:live:cid-joe"
                )],
                "_metadata": {}
            }),
        ),
        (
            200,
            json!([{
                "mri": "8:live:cid-joe",
                "displayName": "Jo Example",
                "email": "joe@example.net"
            }]),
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
        Some("joe@example.net")
    );
    let bodies = transport
        .bodies()
        .into_iter()
        .map(|body| body.to_string())
        .collect::<Vec<_>>();
    assert!(
        bodies.iter().any(|body| body.contains("8:live:cid-joe")),
        "short profile must be asked with the live MRI, bodies={bodies:?}"
    );
    assert!(
        !bodies.iter().any(|body| body.contains("8:orgid:cid-joe")),
        "a live MRI must not be rewritten as an org id"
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

    assert!(provider.load_more_conversations().is_err());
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
        empty_short_profile(),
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

    let older = provider.load_more_conversations().expect("older Org page");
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
fn org_older_page_keeps_a_meeting_chat_in_the_conversation_list() {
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
        empty_short_profile(),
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
        empty_short_profile(),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");
    let older = provider.load_more_conversations().expect("older Org page");
    assert_eq!(older.len(), 2);
    assert_eq!(older[0].id, "19:meet@thread.v2");
    assert_eq!(older[0].kind, xbabel_core::ConversationKind::MeetingChat);
    assert_eq!(older[0].title, "Sprint");
    assert_eq!(older[1].id, "19:grace_me@unq.gbl.spaces");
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
        empty_short_profile(),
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
        empty_short_profile(),
    ]);
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("first Org page");
    let older = provider.load_more_conversations().expect("older Org page");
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
    let older = provider.load_more_conversations().expect("older Org page");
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
        empty_short_profile(),
        (
            200,
            json!({
                "conversations": [direct("19:grace_me@unq.gbl.spaces", "Grace Hopper")],
                "_metadata": {}
            }),
        ),
        empty_short_profile(),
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
    provider.load_more_conversations().expect("older Org page");

    let refreshed = provider
        .refresh_newest_conversations()
        .expect("refresh the newest conversations");
    assert!(refreshed.is_empty());
    assert!(
        provider
            .list_conversations()
            .expect("cached page 1")
            .is_empty()
    );
    assert!(!provider.has_older_conversations());
    assert_eq!(
        transport.urls(),
        vec![
            FIRST_PAGE_URL,
            SHORT_PROFILE_URL,
            "https://chatsvc.test/older",
            SHORT_PROFILE_URL,
            FIRST_PAGE_URL,
        ]
    );
}

#[test]
fn org_open_stream_returns_the_newest_lines_without_a_page_number() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": {}
            }),
        ),
        empty_short_profile(),
        (
            200,
            json!({
                "messages": [
                    { "id": "2000", "content": "newest line", "messagetype": "Text" },
                    { "id": "1000", "content": "older line", "messagetype": "Text" }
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

    let lines = provider
        .open_stream("19:ada_me@unq.gbl.spaces")
        .expect("open stream without a page number");

    assert_eq!(
        lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["older line", "newest line"]
    );
}

#[test]
fn org_open_stream_includes_older_lines_already_held() {
    let provider = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("2000", "newest line")],
            2000,
        )
        .with_older_page(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "earlier line")],
        );

    let lines = provider
        .open_stream("19:ada_me@unq.gbl.spaces")
        .expect("open stream with held older lines");

    assert_eq!(
        lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["earlier line", "newest line"]
    );
}

#[test]
fn org_opening_a_listed_chat_fetches_its_messages() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedScript::new(vec![
        (
            200,
            json!({
                "conversations": [direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                "_metadata": {}
            }),
        ),
        empty_short_profile(),
        (
            200,
            json!({
                "messages": [
                    { "id": "2000", "content": "newest line", "messagetype": "Text" },
                    { "id": "1000", "content": "older line", "messagetype": "Text" }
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

    let lines = provider
        .latest_messages("19:ada_me@unq.gbl.spaces")
        .expect("history on open");

    assert_eq!(
        lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["older line", "newest line"]
    );
}

#[tokio::test]
async fn org_list_preview_drops_html_tags() {
    let mut row = direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace");
    row["lastMessage"]["content"] = json!("<p>Ship the hub</p>");
    let transport = SharedScript::new(vec![(
        200,
        json!({ "conversations": [row], "_metadata": {} }),
    )]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("first Org page");

    assert_eq!(
        provider.list_conversations().expect("page 1")[0].latest_line,
        "Ship the hub"
    );
}

#[tokio::test]
async fn org_list_preview_leaves_a_member_event_out() {
    let mut row = direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace");
    row["lastMessage"] = json!({
        "messagetype": "ThreadActivity/AddMember",
        "content": "<addmember><eventtime>1763470900000</eventtime><target>8:orgid:ada</target></addmember>"
    });
    let transport = SharedScript::new(vec![(
        200,
        json!({ "conversations": [row], "_metadata": {} }),
    )]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("first Org page");

    assert_eq!(
        provider.list_conversations().expect("page 1")[0].latest_line,
        ""
    );
}

#[tokio::test]
async fn org_list_knows_when_the_last_message_arrived() {
    let mut row = direct("19:ada_me@unq.gbl.spaces", "Ada Lovelace");
    row["lastMessage"]["originalarrivaltime"] = json!("2026-12-01T10:00:00.000Z");
    let transport = SharedScript::new(vec![(
        200,
        json!({ "conversations": [row], "_metadata": {} }),
    )]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("first Org page");

    assert_eq!(
        provider.latest_message_epoch_secs("19:ada_me@unq.gbl.spaces"),
        Some(1_796_119_200)
    );
}

#[tokio::test]
async fn org_untitled_direct_takes_the_other_members_profile_name() {
    let mut row = direct("19:ada_me@unq.gbl.spaces", "");
    row["lastMessage"] = json!({});
    let transport = SharedScript::new(vec![
        (200, json!({ "conversations": [row], "_metadata": {} })),
        empty_short_profile(),
        (
            200,
            json!({
                "members": [
                    {"id": "8:orgid:me", "role": "Admin"},
                    {"id": "8:orgid:ada", "role": "Admin"}
                ]
            }),
        ),
        (
            200,
            json!({"value": [
                {"mri": "8:orgid:ada", "objectId": "ada", "displayName": "Ada Lovelace"}
            ]}),
        ),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    assert_eq!(
        provider.list_conversations().expect("page 1")[0].title,
        "Ada Lovelace"
    );
}

#[tokio::test]
async fn org_direct_keeps_the_other_name_when_i_sent_last() {
    let mut row = direct("19:me_ada@unq.gbl.spaces", "");
    row["lastMessage"] = json!({
        "imdisplayname": "Jo Example",
        "from": "8:orgid:me",
        "content": "hi"
    });
    let transport = SharedScript::new(vec![
        (200, json!({ "conversations": [row], "_metadata": {} })),
        empty_short_profile(),
        (
            200,
            json!({
                "members": [
                    {"id": "8:orgid:me", "role": "Admin"},
                    {"id": "8:orgid:ada", "role": "Admin"}
                ]
            }),
        ),
        (
            200,
            json!({"value": [
                {"mri": "8:orgid:ada", "objectId": "ada", "displayName": "Ada Lovelace"}
            ]}),
        ),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    assert_eq!(
        provider.list_conversations().expect("page 1")[0].title,
        "Ada Lovelace"
    );
}

#[tokio::test]
async fn org_untitled_group_names_every_other_member() {
    let row = json!({
        "id": "19:group@thread.v2",
        "threadProperties": { "productThreadType": "Chat", "topic": "" },
        "properties": { "alerts": "0" },
        "lastMessage": {}
    });
    let transport = SharedScript::new(vec![
        (200, json!({ "conversations": [row], "_metadata": {} })),
        (
            200,
            json!({
                "members": [
                    {"id": "8:orgid:me", "role": "Admin"},
                    {"id": "8:orgid:ada", "role": "Admin"},
                    {"id": "8:orgid:grace", "role": "Admin"}
                ]
            }),
        ),
        (
            200,
            json!({"value": [
                {"mri": "8:orgid:ada", "objectId": "ada", "displayName": "Ada Lovelace"},
                {"mri": "8:orgid:grace", "objectId": "grace", "displayName": "Grace Hopper"}
            ]}),
        ),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    assert_eq!(
        provider.list_conversations().expect("page 1")[0].title,
        "Ada Lovelace, Grace Hopper"
    );
}

#[tokio::test]
async fn org_untitled_direct_names_a_personal_member_by_its_live_mri() {
    let mut row = direct("19:ada_me@unq.gbl.spaces", "");
    row["lastMessage"] = json!({});
    let transport = SharedScript::new(vec![
        (200, json!({ "conversations": [row], "_metadata": {} })),
        empty_short_profile(),
        (
            200,
            json!({
                "members": [
                    {"id": "8:orgid:me", "role": "Admin"},
                    {"id": "8:live:ada", "role": "Admin"}
                ]
            }),
        ),
        (
            200,
            json!({"value": [
                {"mri": "8:live:ada", "displayName": "Ada Lovelace"}
            ]}),
        ),
    ]);
    let seen = transport.clone();

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    assert_eq!(
        provider.list_conversations().expect("page 1")[0].title,
        "Ada Lovelace"
    );
    assert!(
        seen.bodies()
            .iter()
            .any(|body| body == &json!(["8:live:ada"])),
        "profile lookup must keep the live MRI"
    );
}

#[tokio::test]
async fn org_untitled_direct_keeps_its_name_when_another_profile_lookup_fails() {
    let mut ada = direct("19:ada_me@unq.gbl.spaces", "");
    ada["lastMessage"] = json!({});
    let mut other = direct("19:other_me@unq.gbl.spaces", "");
    other["lastMessage"] = json!({});
    let transport = SharedScript::new(vec![
        (
            200,
            json!({ "conversations": [ada, other], "_metadata": {} }),
        ),
        empty_short_profile(),
        (
            200,
            json!({"members": [
                {"id": "8:orgid:me", "role": "Admin"},
                {"id": "8:orgid:ada", "role": "Admin"}
            ]}),
        ),
        (
            200,
            json!({"members": [
                {"id": "8:orgid:me", "role": "Admin"},
                {"id": "8:live:bad", "role": "Admin"}
            ]}),
        ),
        (
            200,
            json!({"value": [
                {"mri": "8:orgid:ada", "objectId": "ada", "displayName": "Ada Lovelace"}
            ]}),
        ),
        (400, json!({"error": "bad mri"})),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    let ada_title = provider
        .list_conversations()
        .expect("page 1")
        .into_iter()
        .find(|chat| chat.id == "19:ada_me@unq.gbl.spaces")
        .expect("ada")
        .title;
    assert_eq!(ada_title, "Ada Lovelace");
}

#[tokio::test]
async fn org_direct_without_members_gets_email_and_title_from_roster_profile() {
    let mut row = direct("19:ada_me@unq.gbl.spaces", "");
    row["lastMessage"] = json!({
        "content": "hi",
        "from": "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/contacts/8:orgid:me"
    });
    let transport = SharedScript::new(vec![
        (200, json!({ "conversations": [row], "_metadata": {} })),
        (
            200,
            json!({"value": [{
                "mri": "8:orgid:ada",
                "objectId": "ada",
                "displayName": "Ada Lovelace",
                "email": "ada@example.com"
            }]}),
        ),
    ]);

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert_eq!(listed[0].direct_participant_id.as_deref(), Some("ada"));
    assert_eq!(
        listed[0].direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
}

#[tokio::test]
async fn org_untitled_federated_direct_falls_back_to_fetch_federated() {
    let mut row = direct("19:fed_me@unq.gbl.spaces", "");
    row["lastMessage"] = json!({});
    let transport = SharedScript::new(vec![
        (200, json!({ "conversations": [row], "_metadata": {} })),
        empty_short_profile(),
        (
            200,
            json!({
                "members": [
                    {"id": "8:orgid:me", "role": "Admin"},
                    {"id": "8:orgid:fed", "role": "Admin"}
                ]
            }),
        ),
        empty_short_profile(),
        (
            200,
            json!({"value": [{
                "mri": "8:orgid:fed",
                "objectId": "fed",
                "displayName": "Daniel Partner",
                "email": "daniel@partner.example"
            }]}),
        ),
    ]);
    let seen = transport.clone();

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed[0].title, "Daniel Partner");
    assert_eq!(listed[0].direct_participant_id.as_deref(), Some("fed"));
    assert_eq!(
        listed[0].direct_participant_email.as_deref(),
        Some("daniel@partner.example")
    );
    assert!(
        seen.urls()
            .iter()
            .any(|url| url.contains("/users/fetchFederated")),
        "missing org profiles must fall back to fetchFederated, urls={:?}",
        seen.urls()
    );
}

#[tokio::test]
async fn org_untitled_consumer_direct_uses_fetch_tfl_consumers_resolved_users() {
    let mut row = direct("19:uni01_external@thread.v2", "");
    row["lastMessage"] = json!({});
    let transport = SharedScript::new(vec![
        (200, json!({ "conversations": [row], "_metadata": {} })),
        (
            200,
            json!({
                "members": [
                    {"id": "8:orgid:me", "role": "Admin"},
                    {"id": "8:live:.cid.abc123", "role": "Admin"}
                ]
            }),
        ),
        (
            200,
            json!({
                "resolvedUsers": [{
                    "mri": "8:live:.cid.abc123",
                    "displayName": "Joe External",
                    "userPrincipalName": "live.cid",
                    "emailsInfo": [{"address": "joe@example.net", "isPrimary": true}],
                    "type": "TflConsumer"
                }],
                "unresolvedMris": []
            }),
        ),
    ]);
    let seen = transport.clone();

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed[0].title, "Joe External");
    assert_eq!(
        listed[0].direct_participant_id.as_deref(),
        Some("8:live:.cid.abc123")
    );
    assert_eq!(
        listed[0].direct_participant_email.as_deref(),
        Some("joe@example.net")
    );
    assert!(
        seen.urls()
            .iter()
            .any(|url| url.contains("/users/fetchTflConsumers")),
        "live consumer MRI must use fetchTflConsumers, urls={:?}",
        seen.urls()
    );
}

#[tokio::test]
async fn org_tfl_consumer_lookup_ignores_non_live_mris_in_same_page() {
    let mut live_row = direct("19:uni01_external@thread.v2", "");
    live_row["lastMessage"] = json!({});
    let mut bot_row = direct("19:uni01_bot@thread.v2", "");
    bot_row["lastMessage"] = json!({});
    let transport = SharedScript::new(vec![
        (
            200,
            json!({ "conversations": [live_row, bot_row], "_metadata": {} }),
        ),
        (
            200,
            json!({
                "members": [
                    {"id": "8:orgid:me", "role": "Admin"},
                    {"id": "8:live:.cid.abc123", "role": "Admin"}
                ]
            }),
        ),
        (
            200,
            json!({
                "members": [
                    {"id": "8:orgid:me", "role": "Admin"},
                    {"id": "28:bot-guid", "role": "Admin"}
                ]
            }),
        ),
        (
            200,
            json!({
                "resolvedUsers": [{
                    "mri": "8:live:.cid.abc123",
                    "displayName": "Joe External",
                    "type": "TflConsumer"
                }],
                "unresolvedMris": []
            }),
        ),
    ]);
    let seen = transport.clone();

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed[0].title, "Joe External");
    assert!(
        seen.bodies()
            .iter()
            .any(|body| body == &json!(["8:live:.cid.abc123"])),
        "fetchTflConsumers must only send 8:live: MRIs, bodies={:?}",
        seen.bodies()
    );
}

#[tokio::test]
async fn org_untitled_bot_chat_takes_name_from_bot_profiles() {
    let mut row = direct("19:botguid_me@unq.gbl.spaces", "");
    row["lastMessage"] = json!({});
    let transport = SharedScript::new(vec![
        (200, json!({ "conversations": [row], "_metadata": {} })),
        empty_short_profile(),
        (
            200,
            json!({
                "members": [
                    {"id": "8:orgid:me", "role": "Admin"},
                    {"id": "28:botguid", "role": "Admin"}
                ]
            }),
        ),
        (
            200,
            json!({"value": [{
                "mri": "28:botguid",
                "displayName": "Jira Cloud",
                "type": "BOT"
            }]}),
        ),
    ]);
    let seen = transport.clone();

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed[0].title, "Jira Cloud");
    assert!(
        seen.urls()
            .iter()
            .any(|url| url.contains("includeBots=true")),
        "bot MRI must query BotProfiles with includeBots=true, urls={:?}",
        seen.urls()
    );
}
