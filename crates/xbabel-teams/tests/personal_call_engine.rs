//! Personal **Call**s through the engine: who is called, and as whom.

use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use tokio::sync::mpsc;
use xbabel_core::{AccountId, CallCommand, CallProvider, CallStartMedia, CallTarget, Participant};
use xbabel_teams::org_call::{TeamsOrgLiveCallProvider, to_calling_spec};
use xbabel_teams::personal_call::personal_call_identity;
use xbabel_teams::teams_engine::calling;

const MIA_CHAT: &str = "19:uni01_mia@thread.v2";

fn dialed(id: &str) -> calling::CallSpec {
    let (commands, mut sent) = mpsc::unbounded_channel();
    let (_events, events) = mpsc::unbounded_channel();
    let mut provider =
        TeamsOrgLiveCallProvider::new_personal(AccountId("privat".into()), commands, events);
    provider
        .dispatch_call_command(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: MIA_CHAT.into(),
                callees: vec![Participant {
                    id: id.into(),
                    display_name: "Mia".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .expect("dial");
    let CallCommand::Dial { target, .. } = sent.try_recv().expect("the engine gets the Call")
    else {
        panic!("a dial")
    };
    to_calling_spec(&target).expect("spec")
}

#[test]
fn a_personal_call_goes_to_the_engine_with_the_conversation_and_the_consumer_mri() {
    for (id, mri) in [
        ("8:live:mia", "8:live:mia"),
        ("live:mia", "8:live:mia"),
        (".cid.1a2b", "8:live:.cid.1a2b"),
        ("mia", "8:live:mia"),
        (
            "11111111-2222-3333-4444-555555555555",
            "8:orgid:11111111-2222-3333-4444-555555555555",
        ),
    ] {
        let calling::CallSpec::People { callees, thread_id } = dialed(id) else {
            panic!("a Call to people")
        };
        assert_eq!(thread_id, MIA_CHAT);
        assert_eq!(callees.len(), 1);
        assert_eq!(callees[0].mri, mri, "{id}");
        assert_eq!(callees[0].display_name, "Mia");
    }
}

#[test]
fn a_personal_provider_offers_calls_only_while_its_engine_runs() {
    let (commands, sent) = mpsc::unbounded_channel();
    let (_events, events) = mpsc::unbounded_channel();
    let provider =
        TeamsOrgLiveCallProvider::new_personal(AccountId("privat".into()), commands, events);
    assert!(provider.audio_call_ready());
    assert!(!provider.page_plays_ringback());
    drop(sent);
    assert!(!provider.audio_call_ready());
}

/// Answers the chat list and the short profile, and keeps what was asked.
#[derive(Clone)]
struct Page {
    chats: Value,
    profiles: ApiResponse,
    asked: Arc<Mutex<Vec<Request>>>,
}

impl MessageTransport for Page {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let profile = request.url.contains("fetchShortProfile");
        self.asked.lock().unwrap().push(request);
        Ok(if profile {
            self.profiles.clone()
        } else {
            answer(200, json!({ "chats": self.chats }))
        })
    }
}

fn answer(status: u16, body: Value) -> ApiResponse {
    ApiResponse {
        status,
        body,
        retry_after: None,
    }
}

fn own_chat() -> Value {
    json!([{
        "id": MIA_CHAT,
        "isLastMessageFromMe": true,
        "lastMessage": { "from": "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/contacts/8:live:me" },
    }])
}

#[tokio::test]
async fn the_engine_calls_under_the_own_mri_and_name() {
    let page = Page {
        chats: own_chat(),
        profiles: answer(
            200,
            json!({ "value": [{ "mri": "8:live:me", "displayName": "Kim" }] }),
        ),
        asked: Arc::default(),
    };
    let identity = personal_call_identity(&page).await.expect("identity");
    assert_eq!(identity.object_id, "8:live:me");
    assert_eq!(identity.display_name, "Kim");
    assert_eq!(page.asked.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn an_unreadable_name_does_not_keep_the_engine_from_starting() {
    let page = Page {
        chats: own_chat(),
        profiles: answer(500, Value::Null),
        asked: Arc::default(),
    };
    let identity = personal_call_identity(&page).await.expect("identity");
    assert_eq!(identity.object_id, "8:live:me");
    assert_eq!(identity.display_name, "");
}

#[tokio::test]
async fn without_an_own_mri_no_engine_starts() {
    let page = Page {
        chats: json!([]),
        profiles: answer(200, Value::Null),
        asked: Arc::default(),
    };
    assert!(personal_call_identity(&page).await.is_err());
}
