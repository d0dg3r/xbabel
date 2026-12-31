//! The Teams Org **Provider** remembers where its background history load got to: the older
//! page starts before the oldest loaded message, mark read reaches the newest one. Both are
//! asked through the path the **Hub** uses, against a fake chatsvc.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatAction, ChatActionOutcome, ChatProvider, FinishedChatAction};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

const ADA: &str = "19:ada_me@unq.gbl.spaces";

/// Every request chatsvc got. Messages: the latest page holds 1000 and 2000, the page before
/// 1000 holds 800 and 900, the page before 800 holds 700.
#[derive(Clone, Default)]
struct Chatsvc(Arc<Mutex<Vec<Request>>>);

fn message(id: u32) -> Value {
    json!({ "id": id.to_string(), "messagetype": "Text", "content": format!("m{id}") })
}

impl MessageTransport for Chatsvc {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.0.lock().unwrap().push(request.clone());
        let url = &request.url;
        let body = if url.contains("/conversations?") {
            json!({ "conversations": [{
                "id": ADA,
                "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
            }] })
        } else if url.contains("/epochTimeStamp/999?") {
            json!({ "messages": [message(900), message(800)] })
        } else if url.contains("/epochTimeStamp/799?") {
            json!({ "messages": [message(700)] })
        } else if url.contains("/messages/") {
            json!({ "messages": [message(2000), message(1000)] })
        } else {
            json!({ "value": [] })
        };
        Ok(ApiResponse {
            status: 200,
            body,
            retry_after: None,
        })
    }
}

/// A **Provider** whose background load of Ada's **Conversation** has been taken.
fn loaded_provider(chatsvc: &Chatsvc) -> (tokio::runtime::Runtime, TeamsOrgLibraryChat) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime");
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            chatsvc.clone(),
            AccountId("teams-org".into()),
            "emea",
            "8:orgid:me",
        ))
        .expect("first page");
    load_latest(&provider);
    (runtime, provider)
}

fn load_latest(provider: &TeamsOrgLibraryChat) {
    assert!(provider.begin_background_latest_messages(ADA));
    let deadline = Instant::now() + Duration::from_secs(3);
    while provider.take_background_latest_messages().is_none() {
        assert!(Instant::now() < deadline, "history load");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn finish(provider: &mut TeamsOrgLibraryChat, action: ChatAction) -> FinishedChatAction {
    provider.begin_chat_action(action).expect("started");
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(finished) = provider.take_finished_chat_actions().pop() {
            return finished;
        }
        assert!(Instant::now() < deadline, "action");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn older_ids(provider: &mut TeamsOrgLibraryChat) -> Vec<String> {
    let action = ChatAction::LoadOlderMessages {
        conversation_id: ADA.into(),
    };
    match finish(provider, action).result {
        Ok(ChatActionOutcome::Older(lines)) => lines.into_iter().map(|line| line.id).collect(),
        other => panic!("older page: {other:?}"),
    }
}

#[test]
fn the_older_page_starts_before_the_oldest_loaded_message() {
    let chatsvc = Chatsvc::default();
    let (_runtime, mut provider) = loaded_provider(&chatsvc);

    assert_eq!(older_ids(&mut provider), ["800", "900"]);
}

#[test]
fn a_second_older_load_goes_further_back() {
    let chatsvc = Chatsvc::default();
    let (_runtime, mut provider) = loaded_provider(&chatsvc);
    older_ids(&mut provider);

    assert_eq!(older_ids(&mut provider), ["700"]);
}

/// The **Hub** keeps the older messages through a reload, so the next page comes before them.
#[test]
fn an_older_load_after_a_reload_goes_on_where_it_was() {
    let chatsvc = Chatsvc::default();
    let (_runtime, mut provider) = loaded_provider(&chatsvc);
    older_ids(&mut provider);
    load_latest(&provider);

    assert_eq!(older_ids(&mut provider), ["700"]);
}

#[test]
fn mark_read_reaches_the_newest_loaded_message() {
    let chatsvc = Chatsvc::default();
    let (_runtime, mut provider) = loaded_provider(&chatsvc);
    older_ids(&mut provider);

    let action = ChatAction::MarkRead {
        conversation_id: ADA.into(),
    };
    assert_eq!(
        finish(&mut provider, action).result,
        Ok(ChatActionOutcome::Done)
    );

    let requests = chatsvc.0.lock().unwrap();
    let write = requests
        .iter()
        .find(|request| request.url.contains("consumptionhorizon"))
        .expect("horizon write");
    let body = format!("{:?}", write.body);
    assert!(body.contains("2000;"), "{body}");
}
