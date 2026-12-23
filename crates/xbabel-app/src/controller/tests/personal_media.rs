//! A picture attached in a Teams Personal **Conversation** (hub-upstream-ui-ports ticket 08). The
//! Provider is the real one over a scripted Personal page.

use super::avatars_personal::{DIRK, DIRK_CHAT, PERSONAL, runtime};
use super::*;
use std::time::{Duration, Instant};
use xbabel_teams::personal_chat::{PersonalSessionPageFetchTransport, TeamsPersonalLibraryChat};
use xbabel_teams::teams_engine::session::{
    self, App, BoxFuture, Diagnosis, OpenedTab, Session, SessionConfig, TabChannel, Transport,
};

/// The address the message carries: the bare object, which is not the picture itself.
const ATTACHED: &str = "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc";

/// Answers the list, the messages, and the media object; notes each ask for the object.
struct PersonalPageWithPicture {
    asked: Arc<Mutex<Vec<String>>>,
}

fn page_answer(script: &str) -> serde_json::Value {
    let body = if script.contains(&format!("{ATTACHED}/views/original")) {
        serde_json::json!({ "base64": "UE5HIQ==", "contentType": "image/png" })
    } else if script.contains("/updates") {
        serde_json::json!({
            "chats": [{
                "id": DIRK_CHAT,
                "isOneOnOne": true,
                "title": "",
                "lastMessage": { "content": "shot.png", "imdisplayname": "Dan Sample" },
                "members": [{ "mri": DIRK, "friendlyName": "Dan Sample" }]
            }],
            "teams": [],
            "metadata": { "syncToken": "x" }
        })
    } else if script.contains("/messages") {
        serde_json::json!({ "messages": [{
            "id": "1766000000000",
            "messagetype": "RichText/Html",
            "content": "<p>Schau</p>",
            "from": format!("https://teams.live.com/v1/users/ME/contacts/{DIRK}"),
            "imdisplayname": "Dan Sample",
            "originalarrivaltime": "2026-12-20T10:00:00.000Z",
            "properties": { "files": [{ "fileName": "shot.png", "objectUrl": ATTACHED }] }
        }] })
    } else {
        serde_json::json!({})
    };
    serde_json::json!({ "status": 200, "body": body })
}

impl Transport for PersonalPageWithPicture {
    fn check(&self) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(&self, _: App, _: bool) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
        let asked = Arc::clone(&self.asked);
        Box::pin(async move {
            let mut channel = TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(mut call) = channel.commands.recv().await {
                    if !call.begin_dispatch() {
                        continue;
                    }
                    let script = call.params["expression"].as_str().unwrap_or_default();
                    if script.contains(ATTACHED) {
                        asked.lock().unwrap().push(script.to_owned());
                    }
                    let answer = page_answer(script);
                    call.respond(Ok(serde_json::json!({ "result": { "value": answer } })));
                }
            });
            Ok(Some((channel.control, channel.events)))
        })
    }

    fn wake(&self, _: App) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, session::Result<Diagnosis>> {
        Box::pin(async { Ok(Diagnosis::default()) })
    }
}

#[test]
fn hub_asks_once_for_an_attached_picture_and_keeps_the_address_of_the_message() {
    let runtime = runtime();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let page = PersonalPageWithPicture {
        asked: Arc::clone(&asked),
    };
    let session = runtime
        .block_on(Session::with_transport(
            Arc::new(page),
            SessionConfig::for_personal(),
        ))
        .expect("personal page session");
    let store = SqliteHubStore::open_in_memory().expect("in-memory store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot hub");
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(AccountId(PERSONAL.into()), Vec::new())
            .with_live_page_fetch(
                runtime.handle().clone(),
                Arc::new(PersonalSessionPageFetchTransport::new(session)),
            ),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation(DIRK_CHAT)
        .expect("open the Personal Direct");

    hub.settle_open_history();
    hub.request_open_thread_media();
    hub.request_open_thread_media();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut loaded = Vec::new();
    while loaded.is_empty() && Instant::now() < deadline {
        loaded = hub.take_loaded_chat_media();
        std::thread::sleep(Duration::from_millis(5));
    }
    hub.request_open_thread_media();

    assert_eq!(loaded, vec![(ATTACHED.to_owned(), Ok(b"PNG!".to_vec()))]);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(asked.lock().unwrap().len(), 1, "one ask for one picture");
    let carried = hub
        .open_thread()
        .expect("open thread")
        .lines
        .iter()
        .any(|line| {
            line.parts.iter().any(|part| {
                matches!(part, xbabel_core::MessagePart::File { name, url }
                if name == "shot.png" && url == ATTACHED)
            })
        });
    assert!(
        carried,
        "the stream looks the picture up under this address"
    );
}
