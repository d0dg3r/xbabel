//! **Conversation**s somebody new started, as Teams lists and answers them
//! (hub-upstream-ui-ports 33).

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use xbabel_core::{
    AccountId, ChatAction, ChatActionOutcome, ChatProvider, ConversationSummary, DirectoryPerson,
    FinishedChatAction, Participant, ProviderError,
};
use xbabel_teams::org_chat::{ChatRequestAnswer, OrgLiveDirectoryTransport, TeamsOrgLibraryChat};

const ADA: &str = "19:ada_me@unq.gbl.spaces";
const GROUP: &str = "19:group@thread.v2";
const BO: &str = "19:bo_me@unq.gbl.spaces";

#[derive(Clone)]
struct List(Value);

impl MessageTransport for List {
    async fn send(&self, _: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self.0.clone(),
            retry_after: None,
        })
    }
}

/// Records each answer; refuses it when told to.
#[derive(Default)]
struct People {
    answers: Mutex<Vec<ChatRequestAnswer>>,
    refuses: Mutex<bool>,
}

impl OrgLiveDirectoryTransport for People {
    fn search_directory_people(
        &self,
        _: &Handle,
        _: &AccountId,
        _: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        Ok(Vec::new())
    }

    fn open_directory_person(
        &self,
        _: &Handle,
        _: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        Err(ProviderError::unsupported("open"))
    }

    fn answer_chat_request(
        &self,
        _: &Handle,
        answer: ChatRequestAnswer,
    ) -> Result<(), ProviderError> {
        self.answers.lock().unwrap().push(answer);
        match *self.refuses.lock().unwrap() {
            true => Err(ProviderError::new("refused")),
            false => Ok(()),
        }
    }
}

fn direct(id: &str, person: &str, quarantine: Value) -> Value {
    json!({
        "id": id,
        "threadProperties": {"threadType": "chat", "uniquerosterthread": "true"},
        "memberProperties": {"relationshipState": quarantine},
        "members": [{"id": format!("8:orgid:{person}")}, {"id": "8:orgid:me"}],
        "lastMessage": {
            "id": "1", "messagetype": "Text", "content": "hi",
            "from": format!("https://x/v1/users/ME/contacts/8:orgid:{person}"),
            "imdisplayname": person,
        },
    })
}

async fn provider(people: Arc<People>) -> TeamsOrgLibraryChat {
    let list = json!({
        "conversations": [
            // Teams writes the state as an object or as its text.
            direct(ADA, "ada", json!({"inQuarantine": true})),
            direct(BO, "bo", json!("{\"inQuarantine\":false}")),
            {
                "id": GROUP,
                "threadProperties": {"threadType": "chat", "topic": "Trip"},
                "memberProperties": {"relationshipState": "{\"inQuarantine\":true}"},
                "lastMessage": {"id": "2", "messagetype": "Text", "content": "hi"},
            },
        ],
        "_metadata": {},
    });
    let account = AccountId("org".into());
    TeamsOrgLibraryChat::fetch_with_transport(List(list), account, "emea", "8:orgid:me")
        .await
        .expect("list")
        .with_live_directory(Handle::current(), people)
}

fn answer(
    provider: &mut TeamsOrgLibraryChat,
    conversation_id: &str,
    accept: bool,
) -> Result<ChatActionOutcome, ProviderError> {
    let conversation_id = conversation_id.to_owned();
    let action = ChatAction::AnswerChatRequest {
        conversation_id,
        accept,
    };
    let ticket = provider.begin_chat_action(action).expect("started");
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(FinishedChatAction { ticket: of, result }) =
            provider.take_finished_chat_actions().pop()
        {
            assert_eq!(of, ticket);
            return result;
        }
        assert!(Instant::now() < deadline, "no answer");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_says_that_it_is_a_request() {
    let provider = provider(Arc::default()).await;
    assert!(provider.conversation_is_request(ADA));
    assert!(provider.conversation_is_request(GROUP));
    assert!(!provider.conversation_is_request(BO));
    assert!(!provider.conversation_is_request("19:unknown@thread.v2"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_yes_names_the_person_or_the_group() {
    let people = Arc::new(People::default());
    let mut provider = provider(Arc::clone(&people)).await;
    assert_eq!(
        answer(&mut provider, ADA, true),
        Ok(ChatActionOutcome::Done)
    );
    assert_eq!(
        answer(&mut provider, GROUP, true),
        Ok(ChatActionOutcome::Done)
    );
    assert_eq!(
        *people.answers.lock().unwrap(),
        [
            ChatRequestAnswer::AcceptPerson {
                person_id: "ada".into()
            },
            ChatRequestAnswer::AcceptGroup {
                conversation_id: GROUP.into(),
                own_user_id: "8:orgid:me".into()
            },
        ]
    );
    assert!(!provider.conversation_is_request(ADA));
    assert!(!provider.conversation_is_request(GROUP));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_block_names_the_person_and_a_group_has_none() {
    let people = Arc::new(People::default());
    let mut provider = provider(Arc::clone(&people)).await;
    assert_eq!(
        answer(&mut provider, ADA, false),
        Ok(ChatActionOutcome::Done)
    );
    assert!(answer(&mut provider, GROUP, false).is_err());
    let person_id = "ada".into();
    assert_eq!(
        *people.answers.lock().unwrap(),
        [ChatRequestAnswer::Block { person_id }]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_yes_leaves_the_request() {
    let people = Arc::new(People::default());
    *people.refuses.lock().unwrap() = true;
    let mut provider = provider(people).await;
    let refused = answer(&mut provider, ADA, true).expect_err("refused");
    assert_eq!(refused.message, "refused");
    assert!(provider.conversation_is_request(ADA));
}
