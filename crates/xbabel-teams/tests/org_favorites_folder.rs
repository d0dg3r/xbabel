//! «Angeheftet» on Org: new Teams keeps Favorites in the CSA folder «Favorites», not only in
//! `properties.favorite`. No browser, no tokens on disk.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::messages::MessageTransport;
use chatsvc::{Result as ChatResult, SearchIdentity};
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

/// Answers by URL, so the folder read does not depend on request order.
#[derive(Clone)]
struct Routed {
    folders: Arc<Mutex<(u16, Value)>>,
}

impl Routed {
    fn with_folders(status: u16, body: Value) -> Self {
        Self {
            folders: Arc::new(Mutex::new((status, body))),
        }
    }
}

impl MessageTransport for Routed {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let (status, body) = if request.url.contains("/conversationFolders") {
            self.folders.lock().expect("folders").clone()
        } else if request.url.contains("/users/ME/conversations?") {
            (
                200,
                json!({
                    "conversations": [direct("19:fav_me@unq.gbl.spaces"), direct("19:other_me@unq.gbl.spaces")],
                    "_metadata": {}
                }),
            )
        } else {
            (200, json!({"value": []}))
        };
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

fn direct(id: &str) -> Value {
    json!({
        "id": id,
        "threadProperties": { "productThreadType": "OneToOneChat", "topic": id },
        "properties": { "alerts": "0" },
        "lastMessage": { "content": "hello", "originalarrivaltime": "2026-05-10T09:00:00.000Z" }
    })
}

fn favorites(ids: &[&str]) -> Value {
    json!({
        "folderHierarchyVersion": 7,
        "conversationFolders": [{
            "id": "t~u~Favorites",
            "folderType": "Favorites",
            "conversationFolderItems": ids
                .iter()
                .map(|id| json!({ "conversationId": id }))
                .collect::<Vec<_>>()
        }]
    })
}

async fn provider_on(transport: Routed) -> TeamsOrgLibraryChat {
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("first Org page");
    provider.follow_favorites_folder().await;
    provider
}

#[tokio::test]
async fn a_conversation_in_the_favorites_folder_is_pinned_without_the_favorite_property() {
    let provider = provider_on(Routed::with_folders(
        200,
        favorites(&["19:fav_me@unq.gbl.spaces"]),
    ))
    .await;

    assert!(provider.conversation_pinned("19:fav_me@unq.gbl.spaces"));
    assert!(!provider.conversation_pinned("19:other_me@unq.gbl.spaces"));
}

#[tokio::test]
async fn a_failed_favorites_folder_read_keeps_the_list_and_counts_as_not_pinned() {
    let provider = provider_on(Routed::with_folders(500, json!({"error": "csa down"}))).await;

    assert_eq!(provider.conversation_list().expect("Org list").len(), 2);
    assert_eq!(provider.conversation_list_error(), None);
    assert!(!provider.conversation_pinned("19:fav_me@unq.gbl.spaces"));
}

#[test]
fn a_newest_page_refresh_reads_the_favorites_folder_again() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = Routed::with_folders(200, favorites(&["19:fav_me@unq.gbl.spaces"]));
    let provider = runtime.block_on(provider_on(transport.clone()));
    *transport.folders.lock().expect("folders") = (200, favorites(&["19:other_me@unq.gbl.spaces"]));

    provider
        .refresh_newest_conversations()
        .expect("refresh the newest page");

    assert!(provider.conversation_pinned("19:other_me@unq.gbl.spaces"));
    assert!(!provider.conversation_pinned("19:fav_me@unq.gbl.spaces"));
}

#[test]
fn a_refresh_whose_folder_read_fails_keeps_the_last_favorites() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = Routed::with_folders(200, favorites(&["19:fav_me@unq.gbl.spaces"]));
    let provider = runtime.block_on(provider_on(transport.clone()));
    *transport.folders.lock().expect("folders") = (500, json!({"error": "csa down"}));

    provider
        .refresh_newest_conversations()
        .expect("refresh the newest page");

    assert!(provider.conversation_pinned("19:fav_me@unq.gbl.spaces"));
}

/// Browser tab that answers each `Runtime.evaluate` in order and keeps the expressions.
#[derive(Default)]
struct ScriptedOrgTab {
    answers: Arc<Mutex<VecDeque<Value>>>,
    expressions: Arc<Mutex<Vec<String>>>,
}

impl session::Transport for ScriptedOrgTab {
    fn check(&self) -> session::BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        app: session::App,
        _with_events: bool,
    ) -> session::BoxFuture<'_, session::Result<Option<session::OpenedTab>>> {
        let answers = Arc::clone(&self.answers);
        let expressions = Arc::clone(&self.expressions);
        Box::pin(async move {
            if app != session::App::Teams {
                return Ok(None);
            }
            let session::TabChannel {
                control,
                mut commands,
                ..
            } = session::TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(command) = commands.recv().await {
                    if command.method != "Runtime.evaluate" {
                        command.respond(Ok(json!({})));
                        continue;
                    }
                    let expression = command.params["expression"].as_str().unwrap_or("");
                    expressions
                        .lock()
                        .expect("expressions")
                        .push(expression.to_owned());
                    if expression.contains("regionGtms") {
                        command.respond(Ok(json!({"result": {"value": {
                            "status": 0,
                            "commercialOrigin": false
                        }}})));
                        continue;
                    }
                    match answers.lock().expect("answers").pop_front() {
                        Some(value) => command.respond(Ok(json!({"result": {"value": value}}))),
                        None => command.respond(Ok(json!({}))),
                    }
                }
            });
            Ok(Some((control, None)))
        })
    }

    fn wake(&self, _app: session::App) -> session::BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(
        &self,
        _: &'static [session::App],
    ) -> session::BoxFuture<'_, session::Result<session::Diagnosis>> {
        Box::pin(async { Ok(session::Diagnosis::default()) })
    }
}

#[tokio::test]
async fn a_live_org_attach_follows_the_favorites_folder_on_the_csa_scope() {
    let tab = Arc::new(ScriptedOrgTab::default());
    tab.answers.lock().expect("answers").extend([
        json!({"results": [{"status": 200, "body": {
            "conversations": [direct("19:fav_me@unq.gbl.spaces")],
            "_metadata": {}
        }}]}),
        json!({"results": [{"status": 200, "body": {"value": []}}]}),
        json!({"results": [{"status": 200, "body": favorites(&["19:fav_me@unq.gbl.spaces"])}]}),
    ]);
    let session = session::Session::with_transport(tab.clone(), session::SessionConfig::default())
        .await
        .expect("org session");
    let identity = SearchIdentity {
        user_id: "signed-in-guid".into(),
        tenant_id: "tenant-id".into(),
    };

    let provider = TeamsOrgLibraryChat::attach_live_session(
        session,
        AccountId("teams-org".into()),
        identity,
        "Joe Example",
    )
    .await
    .expect("live Org attach");

    assert!(provider.conversation_pinned("19:fav_me@unq.gbl.spaces"));
    let expressions = tab.expressions.lock().expect("expressions");
    let folder_read = expressions
        .iter()
        .find(|expression| expression.contains("/conversationFolders"))
        .expect("the folder read goes through the tab");
    assert!(folder_read.contains("https://chatsvcagg.teams.microsoft.com"));
}
