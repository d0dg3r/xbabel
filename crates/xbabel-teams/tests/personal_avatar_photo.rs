//! Teams Personal **Avatar** fetch for consumer **Participant**s (ADR-0032): `fetchShortProfile`
//! gives `imageUri`, the Personal MT `profilepicturev2` proxy gives the bytes. No browser, no tokens.

use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatProvider, ProviderPhotoKind};
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};

const DIRK: &str = "8:live:.cid.d1d1d1d1d1d1d1d1";
const DIRK_IMAGE_URI: &str =
    "https://substrate.office.com/profile/v1.0/users/cid:D1D1D1D1D1D1D1D1/image/$value?hashKey=''";

/// What the fake answers to the photo proxy request.
#[derive(Clone)]
enum Proxy {
    Answer(u16, Value),
    TransportError,
}

/// Fake Personal page-fetch transport scripted per URL.
#[derive(Clone)]
struct ScriptedPersonalPage {
    short_profile: (u16, Value),
    proxy: Proxy,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl ScriptedPersonalPage {
    fn new(short_profile: Value, proxy: Proxy) -> Self {
        Self {
            short_profile: (200, short_profile),
            proxy,
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn proxy_requests(&self) -> Vec<Request> {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.url.contains("/profilepicturev2"))
            .cloned()
            .collect()
    }
}

impl MessageTransport for ScriptedPersonalPage {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request.clone());
        let (status, body) = if request.url.contains("/fetchShortProfile") {
            self.short_profile.clone()
        } else if request.url.contains("/profilepicturev2") {
            match &self.proxy {
                Proxy::Answer(status, body) => (*status, body.clone()),
                Proxy::TransportError => {
                    return Err(chatsvc::Error::UnexpectedAnswer("page went away".into()));
                }
            }
        } else {
            (404, Value::Null)
        };
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

fn dirk_profile(image_uri: &str) -> Value {
    json!({
        "type": "Microsoft.SkypeSpaces.MiddleTier.Models.IUserIdentity",
        "value": [{
            "mri": DIRK,
            "displayName": "Dan Sample",
            "imageUri": image_uri,
            "type": "SkypeConsumer"
        }]
    })
}

fn fetch_dirk(page: &ScriptedPersonalPage) -> Result<Option<(Vec<u8>, String)>, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(
                runtime.handle().clone(),
                Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
            );
    let fetcher = provider
        .avatar_photo_fetcher(ProviderPhotoKind::User, DIRK)
        .expect("a live Personal provider serves consumer photos");
    fetcher()
}

#[test]
fn personal_fetcher_returns_the_proxy_photo_when_the_profile_has_an_image_uri() {
    // "JPG!" in base64 is "SlBHIQ=="
    let page = ScriptedPersonalPage::new(
        dirk_profile(DIRK_IMAGE_URI),
        Proxy::Answer(
            200,
            json!({"base64": "SlBHIQ==", "contentType": "image/jpeg"}),
        ),
    );

    let photo = fetch_dirk(&page).expect("200 from the proxy is a photo");

    assert_eq!(photo, Some((b"JPG!".to_vec(), "image/jpeg".to_owned())));
    let proxy = page.proxy_requests();
    assert_eq!(proxy.len(), 1);
    assert_eq!(
        proxy[0].url,
        "https://teams.live.com/api/mt/beta/users/8:live:.cid.d1d1d1d1d1d1d1d1/profilepicturev2\
         ?displayname=Dan%20Sample\
         &imageUri=https%3A%2F%2Fsubstrate.office.com%2Fprofile%2Fv1.0%2Fusers%2Fcid%3AD1D1D1D1D1D1D1D1%2Fimage%2F%24value%3FhashKey%3D''\
         &size=HR240x240"
    );
    assert!(proxy[0].binary, "the photo is a binary page-fetch");
    let short_profile = page
        .requests
        .lock()
        .unwrap()
        .iter()
        .find(|request| request.url.contains("/fetchShortProfile"))
        .cloned()
        .expect("imageUri comes from fetchShortProfile");
    assert!(
        short_profile
            .url
            .starts_with("https://teams.live.com/api/mt/beta/users/")
    );
    assert_eq!(short_profile.body, Some(json!([DIRK])));
}

#[test]
fn personal_fetcher_answers_none_without_a_proxy_request_when_image_uri_is_empty() {
    let page = ScriptedPersonalPage::new(
        dirk_profile(""),
        Proxy::Answer(
            200,
            json!({"base64": "SU5JVA==", "contentType": "image/jpeg"}),
        ),
    );

    assert_eq!(fetch_dirk(&page), Ok(None));
    assert!(
        page.proxy_requests().is_empty(),
        "no imageUri, no proxy call: the server would draw an initials image"
    );
}

#[test]
fn personal_fetcher_answers_none_when_the_proxy_has_no_photo() {
    let page = ScriptedPersonalPage::new(
        dirk_profile(DIRK_IMAGE_URI),
        Proxy::Answer(404, Value::Null),
    );

    assert_eq!(fetch_dirk(&page), Ok(None));
}

#[test]
fn personal_fetcher_fails_on_auth_server_and_transport_errors() {
    for proxy in [
        Proxy::Answer(
            401,
            json!({"skypetoken": "secret-skype", "cookie": "secret-cookie"}),
        ),
        Proxy::Answer(503, Value::Null),
        Proxy::TransportError,
    ] {
        let page = ScriptedPersonalPage::new(dirk_profile(DIRK_IMAGE_URI), proxy);
        let error = fetch_dirk(&page).expect_err("an error backs off; it is not «no photo»");
        assert!(
            !error.contains("secret"),
            "the error the Hub may log carries no answer body: {error}"
        );
    }
}

#[test]
fn personal_fetcher_fails_when_the_short_profile_lookup_fails() {
    let mut page = ScriptedPersonalPage::new(Value::Null, Proxy::Answer(404, Value::Null));
    page.short_profile = (401, json!("authz_http_401"));

    assert!(fetch_dirk(&page).is_err());
    assert!(page.proxy_requests().is_empty());
}

#[test]
fn personal_fetcher_fails_when_the_short_profile_does_not_list_the_participant() {
    for short_profile in [
        json!({"value": []}),
        json!({"value": [{"mri": "8:live:someone-else", "imageUri": DIRK_IMAGE_URI}]}),
    ] {
        let page = ScriptedPersonalPage::new(short_profile, Proxy::Answer(404, Value::Null));

        assert!(
            fetch_dirk(&page).is_err(),
            "a profile that is not there backs off; it is not «no photo»"
        );
        assert!(page.proxy_requests().is_empty());
    }
}

#[test]
fn personal_fetcher_finds_the_participant_whatever_the_case_of_its_mri() {
    let mut profile = dirk_profile(DIRK_IMAGE_URI);
    profile["value"][0]["mri"] = json!(DIRK.to_uppercase());
    let page = ScriptedPersonalPage::new(
        profile,
        Proxy::Answer(
            200,
            json!({"base64": "SlBHIQ==", "contentType": "image/jpeg"}),
        ),
    );

    assert_eq!(
        fetch_dirk(&page),
        Ok(Some((b"JPG!".to_vec(), "image/jpeg".to_owned())))
    );
}

#[test]
fn personal_provider_offers_no_fetcher_for_team_logos_or_work_identities() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let page = ScriptedPersonalPage::new(dirk_profile(DIRK_IMAGE_URI), Proxy::TransportError);
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(
                runtime.handle().clone(),
                Arc::new(PersonalChatsvcPageFetchTransport::new(page)),
            );

    assert!(
        provider
            .avatar_photo_fetcher(ProviderPhotoKind::Team, "team-1")
            .is_none()
    );
    assert!(
        provider
            .avatar_photo_fetcher(ProviderPhotoKind::User, "8:orgid:work-oid")
            .is_none(),
        "work identities are served by the Org Account"
    );
    let offline =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    assert!(
        offline
            .avatar_photo_fetcher(ProviderPhotoKind::User, DIRK)
            .is_none(),
        "without a live page there is nothing to fetch with"
    );
}
