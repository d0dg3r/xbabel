//! DirectoryPerson search and open — Org + Personal, fake transports, no browser/tokens.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::messages::MessageTransport;
use chatsvc::pins::CsaTransport;
use chatsvc::{Result as ChatResult, SearchIdentity};
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ContextKind, ConversationKind, DirectoryPerson};
use xbabel_teams::org_chat::{
    open_org_directory_person, search_org_directory_people,
};
use xbabel_teams::personal_chat::{
    open_personal_directory_person, search_personal_directory_people,
};

struct Canned {
    answers: Mutex<VecDeque<Value>>,
    requests: Mutex<Vec<Request>>,
}

impl MessageTransport for &Canned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request.clone());
        Ok(ApiResponse {
            status: 200,
            body: self
                .answers
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_default(),
            retry_after: None,
        })
    }
}

impl CsaTransport for &Canned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        MessageTransport::send(self, request).await
    }
}

#[tokio::test]
async fn personal_search_returns_directory_person_from_teams_live() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "ada@example.test": {
                    "status": "Success",
                    "userProfiles": [{
                        "mri": "8:live:ada",
                        "displayName": "Ada Lovelace",
                        "email": "ada@example.test",
                        "type": "SkypeConsumer"
                    }]
                }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let hits = search_personal_directory_people(
        &transport,
        &AccountId("teams-personal".into()),
        "ada@example.test",
    )
    .await
    .expect("Personal DirectoryPerson search should succeed on a fake transport");

    assert_eq!(hits.len(), 1);
    let hit = &hits[0];
    assert_eq!(hit.id, "ada");
    assert_eq!(hit.account_id, AccountId("teams-personal".into()));
    assert_eq!(hit.display_name, "Ada Lovelace");
    assert_eq!(hit.email.as_deref(), Some("ada@example.test"));

    let urls = transport.requests.lock().unwrap();
    assert!(
        urls.iter().any(|req| {
            req.url == "https://teams.live.com/api/mt/beta/users/searchUsers"
        }),
        "Personal search must hit teams.live.com searchUsers, got {urls:?}"
    );
}

#[tokio::test]
async fn org_search_returns_directory_person_from_substrate() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "Groups": [{
                    "Type": "People",
                    "Suggestions": [{
                        "DisplayName": "Ada Lovelace",
                        "EmailAddresses": ["ada@contoso.example"],
                        "MRI": "8:orgid:ada-id",
                        "ExternalDirectoryObjectId": "ada-id",
                        "PeopleType": "Person"
                    }]
                }]
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };
    let identity = SearchIdentity {
        user_id: "me".into(),
        tenant_id: "tenant".into(),
    };

    let hits = search_org_directory_people(
        &transport,
        &AccountId("teams-org".into()),
        identity,
        "Ada",
    )
    .await
    .expect("Org DirectoryPerson search should succeed on a fake transport");

    assert_eq!(hits.len(), 1);
    let hit = &hits[0];
    assert_eq!(hit.id, "ada-id");
    assert_eq!(hit.account_id, AccountId("teams-org".into()));
    assert_eq!(hit.display_name, "Ada Lovelace");
    assert_eq!(hit.email.as_deref(), Some("ada@contoso.example"));

    let urls = transport.requests.lock().unwrap();
    assert!(
        urls.iter()
            .any(|req| req.url.contains("substrate.office.com")
                && req.url.contains("/search/api/v1/suggestions")),
        "Org search must use Substrate people suggestions, got {urls:?}"
    );
}

#[tokio::test]
async fn opening_org_directory_person_starts_conversation_with_participant() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "location": "https://emea.ng.msg.teams.microsoft.com/v1/threads/19%3Ame_ada-id%40unq.gbl.spaces"
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };
    let person = DirectoryPerson {
        id: "ada-id".into(),
        account_id: AccountId("teams-org".into()),
        display_name: "Ada Lovelace".into(),
        email: Some("ada@contoso.example".into()),
    };

    let (conversation, participant) =
        open_org_directory_person(&transport, &person, "me", "emea")
            .await
            .expect("open Org DirectoryPerson");

    assert_eq!(conversation.id, "19:me_ada-id@unq.gbl.spaces");
    assert_eq!(conversation.account_id, AccountId("teams-org".into()));
    assert_eq!(conversation.context, ContextKind::Work);
    assert_eq!(conversation.kind, ConversationKind::Direct);
    assert_eq!(conversation.title, "Ada Lovelace");
    assert_eq!(participant.id, "ada-id");
    assert_eq!(participant.display_name, "Ada Lovelace");
    assert_eq!(participant.email.as_deref(), Some("ada@contoso.example"));

    let urls = transport.requests.lock().unwrap();
    assert!(
        urls.iter().any(|req| {
            req.url.contains("teams.cloud.microsoft/api/chatsvc/") && req.url.ends_with("/threads")
        }),
        "Org open must create a chatsvc thread, got {urls:?}"
    );
}

#[test]
fn opening_personal_directory_person_starts_conversation_with_participant() {
    let person = DirectoryPerson {
        id: "ada".into(),
        account_id: AccountId("teams-personal".into()),
        display_name: "Ada Lovelace".into(),
        email: Some("ada@example.test".into()),
    };

    let (conversation, participant) =
        open_personal_directory_person(&person, "me").expect("open Personal DirectoryPerson");

    assert_eq!(conversation.id, "19:ada_me@unq.gbl.spaces");
    assert_eq!(conversation.context, ContextKind::Personal);
    assert_eq!(conversation.kind, ConversationKind::Direct);
    assert_eq!(conversation.title, "Ada Lovelace");
    assert_eq!(participant.id, "ada");
    assert_eq!(participant.display_name, "Ada Lovelace");
}
