//! teams-engine-upstream-wave-3 11: a voice message is sent to and read from a
//! **Conversation**, Org and Personal. Fake transports only — no browser, no media store.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use tokio::runtime::{Handle, Runtime};
use xbabel_core::{
    AccountId, ChatAction, ChatActionOutcome, ChatLine, ChatProvider, ConversationSummary,
    DirectoryPerson, LatestContent, MessagePart, Participant, PresenceStatus, ProviderError,
    SendAttempt, VoiceClip,
};
use xbabel_teams::org_chat::{OrgLiveDirectoryTransport, TeamsOrgLibraryChat, latest_org_messages};
use xbabel_teams::personal_chat::{
    PersonalChatsvcPageFetchTransport, PersonalConversationListing, PersonalLivePageFetchTransport,
    PersonalMessageChange, TeamsPersonalLibraryChat, latest_personal_messages,
};

const ADA: &str = "19:ada_me@unq.gbl.spaces";
const RECORDING: &str = "https://de-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/audio";

type Uploads = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

/// chatsvc: one list row, a thread with `message`, and a server id for every post.
#[derive(Clone, Default)]
struct Chatsvc {
    message: Value,
    posts: Arc<Mutex<Vec<Request>>>,
}

impl MessageTransport for Chatsvc {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let body = if request.method == Method::Post && request.url.ends_with("/messages") {
            self.posts.lock().unwrap().push(request);
            json!({ "OriginalArrivalTime": 1700000005000_i64 })
        } else if request.url.contains("/messages") {
            json!({ "messages": [self.message] })
        } else {
            json!({ "conversations": [{
                "id": ADA,
                "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                "lastMessage": self.message
            }] })
        };
        Ok(ApiResponse {
            status: 200,
            body,
            retry_after: None,
        })
    }
}

/// The media store: keeps what was uploaded and names it [`RECORDING`], or refuses.
#[derive(Clone, Default)]
struct MediaStore {
    uploads: Uploads,
    refuses: bool,
}

impl MediaStore {
    fn take(&self, conversation_id: &str, bytes: &[u8]) -> Result<String, ProviderError> {
        if self.refuses {
            return Err(ProviderError::new("media store is full"));
        }
        let upload = (conversation_id.to_owned(), bytes.to_vec());
        self.uploads.lock().unwrap().push(upload);
        Ok(RECORDING.to_owned())
    }
}

impl OrgLiveDirectoryTransport for MediaStore {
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

    fn upload_voice(
        &self,
        _: &Handle,
        conversation_id: &str,
        bytes: &[u8],
    ) -> Result<String, ProviderError> {
        self.take(conversation_id, bytes)
    }
}

/// The Personal page: uploads land in the media store, posts on the fake chatsvc.
struct PersonalPage {
    store: MediaStore,
    chatsvc: PersonalChatsvcPageFetchTransport<Chatsvc>,
}

impl PersonalLivePageFetchTransport for PersonalPage {
    fn search_directory_people(
        &self,
        _: &Handle,
        _: &AccountId,
        _: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        Ok(Vec::new())
    }

    fn list_conversations(
        &self,
        _: &Handle,
        _: &AccountId,
        _: &str,
    ) -> Result<PersonalConversationListing, ProviderError> {
        Err(ProviderError::unsupported("list"))
    }

    fn latest_messages(&self, _: &Handle, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(
        &self,
        _: &Handle,
        _: &str,
        _: &str,
        _: &str,
        _: SendAttempt,
    ) -> Result<String, ProviderError> {
        Err(ProviderError::unsupported("send_text"))
    }

    fn get_presence(
        &self,
        _: &Handle,
        _: &[String],
    ) -> Result<Vec<(String, Option<PresenceStatus>)>, ProviderError> {
        Ok(Vec::new())
    }

    fn mark_read(&self, _: &Handle, _: &str, _: i64) -> Result<(), ProviderError> {
        Ok(())
    }

    fn change_message(
        &self,
        _: &Handle,
        _: &str,
        _: &str,
        _: PersonalMessageChange,
    ) -> Result<(), ProviderError> {
        Ok(())
    }

    fn fetch_participant_photo(
        &self,
        _: &Handle,
        _: &str,
    ) -> Result<Option<(Vec<u8>, String)>, ProviderError> {
        Ok(None)
    }

    fn upload_voice(
        &self,
        _: &Handle,
        conversation_id: &str,
        bytes: &[u8],
    ) -> Result<String, ProviderError> {
        self.store.take(conversation_id, bytes)
    }

    fn post_voice(
        &self,
        runtime: &Handle,
        conversation_id: &str,
        url: &str,
        seconds: u32,
        display_name: &str,
        attempt: SendAttempt,
    ) -> Result<String, ProviderError> {
        self.chatsvc.post_voice(
            runtime,
            conversation_id,
            url,
            seconds,
            display_name,
            attempt,
        )
    }
}

fn runtime() -> Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

fn org(runtime: &Runtime, chatsvc: &Chatsvc, store: &MediaStore) -> Box<dyn ChatProvider> {
    let account = AccountId("teams-org".into());
    let listed =
        TeamsOrgLibraryChat::fetch_with_transport(chatsvc.clone(), account, "emea", "8:orgid:me");
    let provider = runtime.block_on(listed).expect("first page");
    Box::new(provider.with_live_directory(runtime.handle().clone(), Arc::new(store.clone())))
}

fn personal(runtime: &Runtime, chatsvc: &Chatsvc, store: &MediaStore) -> Box<dyn ChatProvider> {
    let page = PersonalPage {
        store: store.clone(),
        chatsvc: PersonalChatsvcPageFetchTransport::new(chatsvc.clone()),
    };
    Box::new(
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(runtime.handle().clone(), Arc::new(page)),
    )
}

fn sent(provider: &mut dyn ChatProvider) -> Result<ChatActionOutcome, ProviderError> {
    let ticket = provider
        .begin_chat_action(ChatAction::SendVoice {
            conversation_id: ADA.into(),
            clip: VoiceClip::new(b"recorded".to_vec(), 72),
        })
        .expect("started");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(finished) = provider.take_finished_chat_actions().pop() {
            assert_eq!(finished.ticket, ticket);
            return finished.result;
        }
        assert!(Instant::now() < deadline, "the send did not finish");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn voice_message(content: Value) -> Value {
    let card = json!([{
        "cardClientId": "c1",
        "contentType": "application/vnd.microsoft.card.audio",
        "content": content,
    }]);
    json!({
        "id": "1700000005000",
        "messagetype": "RichText/Html",
        "content": r#"<p><span itemid="c1" itemscope="" itemtype="http://schema.skype.com/InputExtension"></span></p>"#,
        "properties": { "cards": card.to_string() },
    })
}

fn read(message: Value) -> [ChatLine; 2] {
    let chatsvc = Chatsvc {
        message,
        ..Chatsvc::default()
    };
    runtime().block_on(async {
        let mut org = latest_org_messages(chatsvc.clone(), ADA, "emea")
            .await
            .unwrap();
        let mut personal = latest_personal_messages(chatsvc, ADA).await.unwrap();
        [org.remove(0), personal.remove(0)]
    })
}

#[test]
fn a_voice_message_is_uploaded_for_the_conversation_and_posted_as_its_card() {
    let runtime = runtime();
    for open in [org, personal] {
        let (chatsvc, store) = (Chatsvc::default(), MediaStore::default());
        let mut provider = open(&runtime, &chatsvc, &store);
        assert!(provider.message_action_support().voice_message);

        let message_id = "1700000005000".to_owned();
        assert_eq!(
            sent(provider.as_mut()),
            Ok(ChatActionOutcome::Sent { message_id })
        );
        let uploads = store.uploads.lock().unwrap().clone();
        assert_eq!(uploads, [(ADA.to_owned(), b"recorded".to_vec())]);

        let posts = chatsvc.posts.lock().unwrap();
        assert_eq!(posts.len(), 1);
        let body = posts[0].body.as_ref().expect("a posted message");
        let cards = body.pointer("/properties/cards").and_then(Value::as_str);
        let cards: Value = serde_json::from_str(cards.expect("cards as text")).unwrap();
        let expected = json!({"duration": "PT72S", "media": [{"url": RECORDING}]});
        assert_eq!(cards[0]["content"], expected);
        assert_eq!(
            cards[0]["contentType"],
            "application/vnd.microsoft.card.audio"
        );
        let mark = format!("itemid=\"{}\"", cards[0]["cardClientId"].as_str().unwrap());
        assert!(body["content"].as_str().unwrap().contains(&mark), "{body}");
    }
}

#[test]
fn a_recording_the_media_store_refuses_posts_nothing() {
    let runtime = runtime();
    for open in [org, personal] {
        let chatsvc = Chatsvc::default();
        let store = MediaStore {
            refuses: true,
            ..MediaStore::default()
        };
        let err = sent(open(&runtime, &chatsvc, &store).as_mut()).expect_err("refused");
        assert_eq!(err.message, "media store is full");
        assert!(chatsvc.posts.lock().unwrap().is_empty());
    }
}

#[test]
fn a_received_voice_message_is_a_recording_with_its_length() {
    for (duration, seconds) in [("PT1M12.5S", 72), ("PT0S", 0), ("soon", 0)] {
        let content = json!({"duration": duration, "media": [{"url": RECORDING}]});
        for content in [content.clone(), Value::String(content.to_string())] {
            for line in read(voice_message(content)) {
                let url = RECORDING.to_owned();
                assert_eq!(line.parts, [MessagePart::Voice { url, seconds }]);
                assert_eq!(line.body, "");
                // An edit would post words in place of the recording.
                assert!(line.edit_locked);
                assert!(!line.delete_locked);
            }
        }
    }
}

#[test]
fn a_recording_outside_the_media_store_of_teams_is_never_a_voice_message() {
    for url in [
        "https://example.com/v1/objects/0-a/views/audio",
        "",
        "file:///etc/passwd",
    ] {
        for line in read(voice_message(json!({"media": [{"url": url}]}))) {
            let voice = |part: &MessagePart| matches!(part, MessagePart::Voice { .. });
            assert!(!line.parts.iter().any(voice), "{url}");
        }
    }
}

#[test]
fn a_list_row_says_that_its_last_message_is_a_voice_message() {
    let content = json!({"duration": "PT3S", "media": [{"url": RECORDING}]});
    let chatsvc = Chatsvc {
        message: voice_message(content),
        ..Chatsvc::default()
    };
    let runtime = runtime();
    let provider = org(&runtime, &chatsvc, &MediaStore::default());
    let rows = provider.list_conversations().unwrap();
    assert_eq!(rows[0].latest_line, LatestContent::Voice.latest_line());
}
