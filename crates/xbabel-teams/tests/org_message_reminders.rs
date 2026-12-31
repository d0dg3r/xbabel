//! Reminders on messages of a Teams Org **Account**: read, set, completed and removed over
//! chatsvc, off the caller. Fake transport.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_core::{
    AccountId, ChatAction, ChatActionOutcome, ChatProvider, MessageReminder, ProviderError,
    ReminderChange,
};
use xbabel_teams::org_chat::{TeamsOrgLibraryChat, latest_org_messages};
use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

const CHANNEL: &str = "19:abc@thread.tacv2";

#[derive(Clone, Default)]
struct Chatsvc {
    writes: Arc<Mutex<Vec<Request>>>,
    refuses: bool,
}

fn entry(message_id: u64, due: i64, completed: i64) -> Value {
    json!({"messagetype": "Text", "content": "", "properties": {
        "activity": {
            "sourceThreadId": CHANNEL,
            "sourceMessageId": message_id,
            "sourceReplyChainId": 1791368000000u64,
            "sourceUserImDisplayName": "Ada",
            "messagePreview": "hello",
        },
        "duedate": due,
        "completeddate": completed,
    }})
}

impl MessageTransport for Chatsvc {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let body = if request.url.contains("48%3Areminders") {
            json!({"messages": [
                entry(1791368000001, 1_797_667_200_000, 0),
                entry(1791368000002, 1_797_667_100_000, 1_797_667_150_000),
            ]})
        } else if request.url.contains("/messages?") {
            json!({"messages": [
                {"id": "1791368000001", "parentMessageId": "1791368000000",
                 "messagetype": "Text", "content": "an answer"},
                {"id": "1791368000000", "parentMessageId": "1791368000000",
                 "messagetype": "Text", "content": "the post"},
            ]})
        } else {
            json!({"conversations": [], "value": []})
        };
        let write = request.method != Method::Get && request.url.contains("rcmetadata");
        if write {
            self.writes.lock().unwrap().push(request);
        }
        Ok(ApiResponse {
            status: if write && self.refuses { 403 } else { 200 },
            body,
            retry_after: None,
        })
    }
}

fn provider(chatsvc: &Chatsvc) -> (tokio::runtime::Runtime, TeamsOrgLibraryChat) {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            chatsvc.clone(),
            AccountId("teams-org".into()),
            "emea",
            "8:orgid:me",
        ))
        .expect("first page");
    (runtime, provider)
}

fn within<T>(mut take: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(taken) = take() {
            return taken;
        }
        assert!(Instant::now() < deadline, "nothing landed");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn run(
    provider: &mut TeamsOrgLibraryChat,
    change: ReminderChange,
) -> Result<ChatActionOutcome, ProviderError> {
    provider
        .begin_chat_action(ChatAction::ChangeReminder {
            conversation_id: CHANNEL.into(),
            root_id: "1791368000000".into(),
            message_id: "1791368000001".into(),
            change,
        })
        .expect("started");
    within(|| provider.take_finished_chat_actions().pop()).result
}

#[test]
fn the_reminders_that_are_not_completed_are_read_in_the_background() {
    let (_runtime, provider) = provider(&Chatsvc::default());
    assert!(provider.message_action_support().remind);
    assert!(provider.begin_background_reminders());
    let listed = within(|| provider.take_background_reminders()).expect("list");
    assert_eq!(
        listed,
        [MessageReminder {
            conversation_id: CHANNEL.into(),
            root_id: "1791368000000".into(),
            message_id: "1791368000001".into(),
            author_name: Some("Ada".into()),
            preview: "hello".into(),
            due_epoch_secs: 1_797_667_200,
        }]
    );
    assert!(provider.take_background_reminders().is_none());
}

#[test]
fn set_done_and_remove_reach_the_exchange_of_the_message() {
    let chatsvc = Chatsvc::default();
    let (_runtime, mut provider) = provider(&chatsvc);
    let due_epoch_secs = 1_797_667_200;
    for change in [
        ReminderChange::Due { due_epoch_secs },
        ReminderChange::Done,
        ReminderChange::Remove,
    ] {
        assert_eq!(run(&mut provider, change), Ok(ChatActionOutcome::Done));
    }
    let writes = chatsvc.writes.lock().unwrap();
    assert!(writes.iter().all(|write| {
        write.method == Method::Put && write.url.ends_with("/rcmetadata/1791368000000")
    }));
    let bodies: Vec<Value> = writes.iter().filter_map(|w| w.body.clone()).collect();
    assert_eq!(
        bodies,
        [
            json!({"r": 1_797_667_200_000i64, "mid": 1791368000001u64}),
            json!({"r": 0, "mid": 1791368000001u64}),
            json!({"dr": true, "mid": 1791368000001u64}),
        ]
    );
}

#[test]
fn a_refused_change_is_an_error() {
    let chatsvc = Chatsvc {
        refuses: true,
        ..Chatsvc::default()
    };
    let (_runtime, mut provider) = provider(&chatsvc);
    assert!(run(&mut provider, ReminderChange::Done).is_err());
}

#[tokio::test]
async fn a_channel_answer_knows_the_first_post_of_its_exchange() {
    let lines = latest_org_messages(Chatsvc::default(), CHANNEL, "emea")
        .await
        .expect("lines");
    let roots: Vec<_> = lines.iter().map(|line| line.root_id.as_deref()).collect();
    assert_eq!(roots, [None, Some("1791368000000")]);
}

#[test]
fn without_chatsvc_there_is_nothing_to_read_and_teams_personal_keeps_none() {
    let id = || AccountId("teams".into());
    assert!(!TeamsOrgLibraryChat::connected(id(), Vec::new()).begin_background_reminders());
    let personal = TeamsPersonalLibraryChat::connected(id(), Vec::new());
    assert!(!personal.message_action_support().remind);
}
