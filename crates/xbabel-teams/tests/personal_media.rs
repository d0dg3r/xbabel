//! Pictures of a Teams Personal **Conversation**: a media object needs the token of the page, every
//! other address does not get one. The token stays in the page (ADR-0004).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use session::{
    App, BoxFuture, Diagnosis, OpenedTab, Session, SessionConfig, TabChannel, Transport,
};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_teams::personal_chat::{PersonalSessionPageFetchTransport, TeamsPersonalLibraryChat};

const PICTURE: &[u8] = b"hello";
const PICTURE_BASE64: &str = "aGVsbG8=";
const TOKEN_MODE: &str = r#""authMode":"skype_token""#;

/// A Personal page that notes each script it runs and answers all of them alike.
struct ScriptedPage {
    scripts: Arc<Mutex<Vec<String>>>,
    answer: Value,
}

impl Transport for ScriptedPage {
    fn check(&self) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(&self, app: App, _: bool) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
        assert_eq!(app, App::Personal);
        let scripts = Arc::clone(&self.scripts);
        let answer = self.answer.clone();
        Box::pin(async move {
            let mut channel = TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(mut call) = channel.commands.recv().await {
                    if !call.begin_dispatch() {
                        continue;
                    }
                    if call.method != "Runtime.evaluate" {
                        call.respond(Ok(json!({})));
                        continue;
                    }
                    let script = call.params["expression"].as_str().unwrap_or_default();
                    scripts.lock().unwrap().push(script.to_owned());
                    call.respond(Ok(json!({ "result": { "value": answer } })));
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

/// What the **Provider** hands back for `url`, and the scripts the page ran for it.
fn fetch(url: &str, answer: Value) -> (Result<Vec<u8>, String>, Vec<String>) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let scripts = Arc::new(Mutex::new(Vec::new()));
    let page = ScriptedPage {
        scripts: Arc::clone(&scripts),
        answer,
    };
    let session = runtime
        .block_on(Session::with_transport(
            Arc::new(page),
            SessionConfig::for_personal(),
        ))
        .expect("personal page session");
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(
                runtime.handle().clone(),
                Arc::new(PersonalSessionPageFetchTransport::new(session)),
            );

    assert!(provider.begin_media_fetch(url));
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut fetched = Vec::new();
    while fetched.is_empty() && Instant::now() < deadline {
        fetched = provider.take_fetched_media();
        std::thread::sleep(Duration::from_millis(5));
    }
    let (address, bytes) = fetched.pop().expect("the fetch ends");
    assert_eq!(address, url, "the picture keeps the address of the message");
    let scripts = scripts.lock().unwrap().clone();
    assert!(
        !provider.begin_media_fetch(url),
        "the caller still holds it"
    );
    provider.forget_media(url);
    assert!(
        provider.begin_media_fetch(url),
        "a released picture loads again"
    );
    (bytes, scripts)
}

/// An answer both page scripts understand.
fn picture_answer() -> Value {
    json!({
        "status": 200,
        "b64": PICTURE_BASE64,
        "body": { "base64": PICTURE_BASE64, "contentType": "image/png" },
    })
}

#[test]
fn a_media_object_is_downloaded_with_the_token_of_the_page() {
    for (address, asked) in [
        (
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc",
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/original",
        ),
        (
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/imgo",
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/imgo",
        ),
        // What a sender puts behind the path does not reach the page script.
        (
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc?a=/api/mt/#/api/mt/",
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/original",
        ),
        (
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/imgo?a=/api/mt/",
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/imgo",
        ),
    ] {
        let (bytes, scripts) = fetch(address, picture_answer());

        assert_eq!(bytes.as_deref(), Ok(PICTURE));
        assert_eq!(scripts.len(), 1);
        assert!(scripts[0].contains(TOKEN_MODE), "{address}");
        assert!(scripts[0].contains(&format!(r#""url":"{asked}""#)));
    }
}

#[test]
fn every_other_address_is_fetched_without_a_token() {
    for address in [
        "https://media.giphy.com/media/abc/giphy.gif",
        "https://contoso.sharepoint.com/sites/demo/plan.png",
        // Only look like a media object.
        "https://evil.example/v1/objects/0-weu-d1-abc/views/original",
        "https://eu-api.asm.skype.com.evil.example/v1/objects/0-weu-d1-abc",
        "https://eu-api.asm.skype.com@evil.example/v1/objects/0-weu-d1-abc",
        "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc%2f..%2fother/views/original",
        "https://eu-api.asm.skype.com/v1/objects/%2e%2e/views/original",
        "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc%5cother/views/original",
        "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/permissions",
    ] {
        let (bytes, scripts) = fetch(address, picture_answer());

        assert_eq!(bytes.as_deref(), Ok(PICTURE), "{address}");
        assert_eq!(scripts.len(), 1);
        assert!(!scripts[0].contains("skype_token"), "{address}");
        assert!(!scripts[0].contains("X-Skypetoken"), "{address}");
        assert!(scripts[0].contains(address), "{address}");
    }
}

#[test]
fn the_page_stops_a_media_object_at_the_limit_for_stream_pictures() {
    let (_, scripts) = fetch(
        "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc",
        picture_answer(),
    );

    assert!(scripts[0].contains(r#""maxBytes":8388608"#));
}

#[test]
fn a_refused_media_object_names_the_status_and_nothing_the_page_said() {
    for (answer, text) in [
        (
            json!({ "status": 403, "body": "Authorization: skype_token s3cr3t" }),
            "Medienabruf fehlgeschlagen (HTTP 403)",
        ),
        (
            json!({ "status": 403, "body": {
                "errorCode": 209, "message": "{\"subCode\":\"AclCheckFailed\"}",
            } }),
            "Medienabruf fehlgeschlagen (HTTP 403)",
        ),
        (
            json!({ "status": 413, "body": "file exceeds 8388608 byte limit" }),
            "Medienabruf fehlgeschlagen (HTTP 413)",
        ),
        (
            json!({ "status": 0, "body": "TypeError: skype_token s3cr3t" }),
            "Medienabruf fehlgeschlagen (HTTP 0)",
        ),
        (
            json!({ "status": 200, "body": { "base64": "s3cr3t!!" } }),
            "Medienabruf fehlgeschlagen",
        ),
        (
            json!({ "status": 200, "body": { "base64": "" } }),
            "Medienabruf fehlgeschlagen",
        ),
    ] {
        let (bytes, _) = fetch(
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc",
            answer,
        );

        assert_eq!(bytes, Err(text.to_owned()));
    }
}
