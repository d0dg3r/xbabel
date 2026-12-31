//! The Teams Personal **Provider** answers the chat action pair (ADR-0038) and the background
//! latest-messages load on its tokio runtime: the caller never waits for teams.live.com.

use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_core::{
    AccountId, ChatAction, ChatActionOutcome, ChatProvider, FinishedChatAction, ProviderErrorKind,
};
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};

const MIA_CHAT: &str = "19:mia_me@unq.gbl.spaces";

/// Fake consumer page: holds every request until released, then answers a message post with
/// the recorded `OriginalArrivalTime`, a read-horizon PUT with 200 and a GET with a history.
#[derive(Clone, Default)]
struct HeldPage {
    released: Arc<(Mutex<bool>, Condvar)>,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl HeldPage {
    fn release(&self) {
        let (open, wake) = &*self.released;
        *open.lock().unwrap() = true;
        wake.notify_all();
    }

    fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }
}

impl MessageTransport for HeldPage {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request.clone());
        let (open, wake) = &*self.released;
        let _open = wake
            .wait_while(open.lock().unwrap(), |open| !*open)
            .unwrap();
        let text = request
            .body
            .as_ref()
            .and_then(|body| body["content"].as_str());
        let broken = text.is_some_and(|text| text.contains("panic"));
        assert!(!broken, "a recorded panic inside the transport");
        let body = match request.method {
            Method::Post => json!({"OriginalArrivalTime": 1765360000300_i64}),
            Method::Put => Value::Null,
            _ => json!({"messages": [
                {"id": "1765360000200", "content": "two", "messagetype": "Text", "imdisplayname": "Mia"},
                {"id": "1765360000100", "content": "one", "messagetype": "Text", "imdisplayname": "Mia"}
            ]}),
        };
        Ok(ApiResponse {
            status: 200,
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

fn personal_chat(runtime: &tokio::runtime::Runtime, page: &HeldPage) -> TeamsPersonalLibraryChat {
    TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
        .with_live_page_fetch(
            runtime.handle().clone(),
            Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
        )
}

fn wait_for_finished(chat: &mut TeamsPersonalLibraryChat) -> Vec<FinishedChatAction> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let finished = chat.take_finished_chat_actions();
        if !finished.is_empty() || Instant::now() > deadline {
            return finished;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_started_send_finishes_with_the_server_message_id_of_the_post_answer() {
    let runtime = runtime();
    let page = HeldPage::default();
    let mut chat = personal_chat(&runtime, &page);

    let ticket = chat
        .begin_chat_action(ChatAction::SendText {
            conversation_id: MIA_CHAT.into(),
            text: "Bis später!".into(),
        })
        .expect("a live Personal send starts");
    assert!(
        chat.take_finished_chat_actions().is_empty(),
        "the post is still held"
    );
    page.release();

    let finished = wait_for_finished(&mut chat);
    assert_eq!(
        finished,
        vec![FinishedChatAction {
            ticket,
            result: Ok(ChatActionOutcome::Sent {
                message_id: "1765360000300".into()
            }),
        }]
    );
    assert!(page.requests()[0].url.ends_with("/messages"));
}

#[test]
fn a_started_mark_read_returns_before_the_horizon_put_and_finishes_once_it_lands() {
    let runtime = runtime();
    let page = HeldPage::default();
    let mut chat = personal_chat(&runtime, &page);

    let ticket = chat
        .begin_chat_action(ChatAction::MarkRead {
            conversation_id: MIA_CHAT.into(),
        })
        .expect("a live Personal mark read starts");
    assert!(
        chat.take_finished_chat_actions().is_empty(),
        "the PUT is still held"
    );
    page.release();

    let finished = wait_for_finished(&mut chat);
    assert_eq!(
        finished,
        vec![FinishedChatAction {
            ticket,
            result: Ok(ChatActionOutcome::Done),
        }]
    );
    let requests = page.requests();
    assert_eq!(requests[0].method, Method::Put);
    assert!(
        requests[0]
            .url
            .ends_with("properties?name=consumptionhorizon")
    );
}

#[test]
fn an_action_personal_does_not_support_finishes_at_once_with_the_not_researched_error() {
    let runtime = runtime();
    let page = HeldPage::default();
    let mut chat = personal_chat(&runtime, &page);

    let ticket = chat
        .begin_chat_action(ChatAction::SendGif {
            conversation_id: MIA_CHAT.into(),
            gif_url: "https://example.org/a.gif".into(),
            title: "zwei".into(),
        })
        .expect("an unsupported action still gets a ticket");

    let finished = chat.take_finished_chat_actions();
    assert_eq!(finished.len(), 1, "finished without waiting");
    assert_eq!(finished[0].ticket, ticket);
    let err = finished[0]
        .result
        .clone()
        .expect_err("a GIF is not researched");
    assert_eq!(err.kind, ProviderErrorKind::NotResearched);
    assert!(
        err.message.contains("gif"),
        "names the action: {}",
        err.message
    );
    assert!(page.requests().is_empty(), "nothing reached teams.live.com");
}

fn wait_for_history(chat: &TeamsPersonalLibraryChat) -> Option<(String, Vec<(String, String)>)> {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if let Some((conversation_id, loaded)) = chat.take_background_latest_messages() {
            let lines = loaded.expect("history loads");
            let lines = lines.into_iter().map(|line| (line.id, line.body)).collect();
            return Some((conversation_id, lines));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}

#[test]
fn the_background_latest_messages_load_returns_at_once_then_yields_the_lines_oldest_first() {
    let runtime = runtime();
    let page = HeldPage::default();
    let chat = personal_chat(&runtime, &page);

    assert!(chat.begin_background_latest_messages(MIA_CHAT));
    assert!(
        chat.take_background_latest_messages().is_none(),
        "the history GET is still held"
    );
    page.release();

    assert_eq!(
        wait_for_history(&chat),
        Some((
            MIA_CHAT.to_owned(),
            vec![
                ("1765360000100".to_owned(), "one".to_owned()),
                ("1765360000200".to_owned(), "two".to_owned()),
            ]
        ))
    );
}

#[test]
fn mark_read_after_a_background_load_writes_the_arrival_of_the_newest_loaded_line() {
    let runtime = runtime();
    let page = HeldPage::default();
    page.release();
    let mut chat = personal_chat(&runtime, &page);
    chat.begin_background_latest_messages(MIA_CHAT);
    wait_for_history(&chat).expect("history lands");

    chat.begin_chat_action(ChatAction::MarkRead {
        conversation_id: MIA_CHAT.into(),
    });
    wait_for_finished(&mut chat);

    let put = page
        .requests()
        .into_iter()
        .find(|request| request.method == Method::Put)
        .expect("the read horizon PUT");
    let horizon = put.body.expect("PUT body")["consumptionhorizon"]
        .as_str()
        .expect("consumptionhorizon string")
        .to_owned();
    assert!(
        horizon.starts_with("1765360000200;"),
        "newest loaded arrival first, got {horizon}"
    );
}

#[test]
fn a_finished_personal_send_wakes_the_hub_once_its_answer_is_ready() {
    let runtime = runtime();
    let page = HeldPage::default();
    let mut chat = personal_chat(&runtime, &page);
    let (woke, wakes) = std::sync::mpsc::channel();
    chat.set_result_waker(xbabel_core::ResultWaker::new(move || {
        let _ = woke.send(());
    }));

    chat.begin_chat_action(ChatAction::SendText {
        conversation_id: MIA_CHAT.into(),
        text: "Bis später!".into(),
    })
    .expect("a live Personal send starts");
    assert!(wakes.try_recv().is_err());
    page.release();

    wakes
        .recv_timeout(Duration::from_secs(10))
        .expect("the finished send wakes the Hub");
    assert_eq!(chat.take_finished_chat_actions().len(), 1);
}

#[test]
fn a_finished_personal_history_load_wakes_the_hub_once_its_lines_are_ready() {
    let runtime = runtime();
    let page = HeldPage::default();
    let mut chat = personal_chat(&runtime, &page);
    let (woke, wakes) = std::sync::mpsc::channel();
    chat.set_result_waker(xbabel_core::ResultWaker::new(move || {
        let _ = woke.send(());
    }));

    assert!(chat.begin_background_latest_messages(MIA_CHAT));
    assert!(wakes.try_recv().is_err());
    page.release();

    wakes
        .recv_timeout(Duration::from_secs(10))
        .expect("the finished load wakes the Hub");
    assert!(chat.take_background_latest_messages().is_some());
}

#[test]
fn a_panic_inside_a_started_action_finishes_it_as_an_error() {
    let runtime = runtime();
    let page = HeldPage::default();
    page.release();
    let mut chat = personal_chat(&runtime, &page);

    let ticket = chat
        .begin_chat_action(ChatAction::SendText {
            conversation_id: MIA_CHAT.into(),
            text: "panic".into(),
        })
        .expect("a live Personal send starts");

    let finished = wait_for_finished(&mut chat);
    assert_eq!(finished.len(), 1, "the action never landed");
    assert_eq!(finished[0].ticket, ticket);
    assert!(finished[0].result.is_err());
}
