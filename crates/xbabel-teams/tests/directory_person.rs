//! DirectoryPerson search and open — Org + Personal, fake transports, no browser/tokens.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::messages::MessageTransport;
use chatsvc::pins::CsaTransport;
use chatsvc::{Result as ChatResult, SearchIdentity};
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatProvider, ContextKind, ConversationKind, DirectoryPerson};
use xbabel_teams::org_chat::{
    OrgChatsvcDirectoryTransport, OrgSessionDirectoryTransport, TeamsOrgLibraryChat,
    open_org_directory_person, resolve_org_search_identity, search_org_directory_people,
};
use xbabel_teams::personal_chat::{
    PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat, open_personal_directory_person,
    search_personal_directory_people,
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
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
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
    assert_eq!(hit.id, "8:live:ada");
    assert_eq!(hit.account_id, AccountId("teams-personal".into()));
    assert_eq!(hit.display_name, "Ada Lovelace");
    assert_eq!(hit.email.as_deref(), Some("ada@example.test"));

    let urls = transport.requests.lock().unwrap();
    assert!(
        urls.iter()
            .any(|req| { req.url == "https://teams.live.com/api/mt/beta/users/searchUsers" }),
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

    let hits =
        search_org_directory_people(&transport, &AccountId("teams-org".into()), identity, "Ada")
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

    let (conversation, participant) = open_org_directory_person(&transport, &person, "me", "emea")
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

#[derive(Clone)]
struct SharedCanned {
    answers: Arc<Mutex<VecDeque<(u16, Value)>>>,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl SharedCanned {
    fn ok(bodies: Vec<Value>) -> Self {
        Self {
            answers: Arc::new(Mutex::new(
                bodies.into_iter().map(|body| (200, body)).collect(),
            )),
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn with_status(status: u16, body: Value) -> Self {
        Self {
            answers: Arc::new(Mutex::new(vec![(status, body)].into())),
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl MessageTransport for SharedCanned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request);
        let (status, body) = self
            .answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or((200, Value::Null));
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

impl CsaTransport for SharedCanned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        MessageTransport::send(self, request).await
    }
}

#[test]
fn org_library_chat_searches_live_substrate_when_connected() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "Groups": [{
            "Type": "People",
            "Suggestions": [{
                "DisplayName": "Grace Hopper",
                "EmailAddresses": ["grace@contoso.example"],
                "MRI": "8:orgid:grace-id",
                "ExternalDirectoryObjectId": "grace-id",
                "PeopleType": "Person"
            }]
        }]
    })]);
    let requests = Arc::clone(&transport.requests);
    let identity = SearchIdentity {
        user_id: "me-aad-id".into(),
        tenant_id: "tenant-id".into(),
    };
    let live = OrgChatsvcDirectoryTransport::new(transport, identity, "me-aad-id", "emea");
    let provider = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_live_directory(runtime.handle().clone(), Arc::new(live));

    let hits = provider
        .search_directory_people("Grace")
        .expect("connected Org provider must query live SubstrateSearch");

    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "grace-id");
    assert_eq!(hits[0].display_name, "Grace Hopper");
    assert_eq!(hits[0].email.as_deref(), Some("grace@contoso.example"));
    let urls = requests.lock().unwrap();
    assert!(
        urls.iter().any(|req| req
            .url
            .contains("substrate.office.com/search/api/v1/suggestions")),
        "expected SubstrateSearch request, got {urls:?}"
    );
}

#[test]
fn org_email_search_resolves_another_organization_by_the_full_address() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![
        json!({ "Groups": [] }),
        json!({
            "mri": "8:orgid:joe-id",
            "displayName": "Joe",
            "mail": "joe@example.net"
        }),
    ]);
    let requests = Arc::clone(&transport.requests);
    let hits = runtime
        .block_on(search_org_directory_people(
            transport,
            &AccountId("teams-org".into()),
            SearchIdentity {
                user_id: "me-aad-id".into(),
                tenant_id: "tenant-id".into(),
            },
            "joe@example.net",
        ))
        .expect("email search");

    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "joe-id");
    assert_eq!(hits[0].display_name, "Joe");
    assert_eq!(hits[0].email.as_deref(), Some("joe@example.net"));
    let urls = requests.lock().unwrap();
    assert!(
        urls.iter().any(|req| req.url.contains("externalsearchv3")),
        "full address must use external directory search, got {urls:?}"
    );
}

#[test]
fn org_email_search_finds_the_person_from_the_local_part() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "Groups": [{
            "Type": "People",
            "Suggestions": [{
                "DisplayName": "Joe",
                "EmailAddresses": ["joe@example.net"],
                "MRI": "8:orgid:joe-id",
                "ExternalDirectoryObjectId": "joe-id",
                "PeopleSubtype": "OrganizationUser"
            }]
        }]
    })]);
    let hits = runtime
        .block_on(search_org_directory_people(
            transport,
            &AccountId("teams-org".into()),
            SearchIdentity {
                user_id: "me-aad-id".into(),
                tenant_id: "tenant-id".into(),
            },
            "joe@example.net",
        ))
        .expect("email search");

    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "joe-id");
    assert_eq!(hits[0].display_name, "Joe");
    assert_eq!(hits[0].email.as_deref(), Some("joe@example.net"));
}

#[test]
fn org_prefix_hit_stays_when_the_rest_of_the_address_returns_nobody() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![
        json!({
            "Groups": [{
                "Type": "People",
                "Suggestions": [{
                    "DisplayName": "JM",
                    "EmailAddresses": ["jm@partner.example.com"],
                    "MRI": "8:orgid:jm-id",
                    "ExternalDirectoryObjectId": "jm-id"
                }]
            }]
        }),
        json!({ "Groups": [] }),
        json!([]),
        json!({ "EntitySets": [] }),
    ]);
    let identity = SearchIdentity {
        user_id: "me-aad-id".into(),
        tenant_id: "tenant-id".into(),
    };
    let live = OrgChatsvcDirectoryTransport::new(transport, identity, "me-aad-id", "emea");
    let provider = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_live_directory(runtime.handle().clone(), Arc::new(live));

    let prefix = provider
        .search_directory_people("jm@")
        .expect("prefix search");
    assert_eq!(prefix.len(), 1);
    assert_eq!(prefix[0].email.as_deref(), Some("jm@partner.example.com"));

    let full = provider
        .search_directory_people("jm@partner.example.com")
        .expect("full address");
    assert_eq!(full.len(), 1);
    assert_eq!(full[0].id, "jm-id");
    assert_eq!(full[0].email.as_deref(), Some("jm@partner.example.com"));
}

#[test]
fn org_directory_search_keeps_a_mailbox_contact_and_a_live_mri() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "Groups": [{
            "Type": "People",
            "Suggestions": [{
                "DisplayName": "Joe",
                "EmailAddresses": ["joe@example.net"],
                "Id": "joe-mail-id",
                "PeopleSubtype": "ImplicitContact"
            }, {
                "DisplayName": "Live Joe",
                "EmailAddresses": ["joe@live.example"],
                "MRI": "8:live:cid-joe",
                "PeopleSubtype": "PersonalContact"
            }]
        }]
    })]);
    let hits = runtime
        .block_on(search_org_directory_people(
            transport,
            &AccountId("teams-org".into()),
            SearchIdentity {
                user_id: "me-aad-id".into(),
                tenant_id: "tenant-id".into(),
            },
            "joe",
        ))
        .expect("directory search");

    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].id, "joe-mail-id");
    assert_eq!(hits[0].display_name, "Joe");
    assert_eq!(hits[0].email.as_deref(), Some("joe@example.net"));
    assert_eq!(hits[1].id, "8:live:cid-joe");
    assert_eq!(hits[1].email.as_deref(), Some("joe@live.example"));
}

#[test]
fn org_email_search_keeps_the_address_when_it_is_not_first() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![
        json!({
            "Groups": [{
                "Type": "People",
                "Suggestions": [{
                    "DisplayName": "Joe",
                    "EmailAddresses": ["other@contoso.example", "joe@example.net"],
                    "Id": "joe-mail-id",
                    "PeopleSubtype": "ImplicitContact"
                }]
            }]
        }),
        json!([]),
    ]);
    let hits = runtime
        .block_on(search_org_directory_people(
            transport,
            &AccountId("teams-org".into()),
            SearchIdentity {
                user_id: "me-aad-id".into(),
                tenant_id: "tenant-id".into(),
            },
            "joe@example.net",
        ))
        .expect("directory search");

    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "joe-mail-id");
    assert_eq!(hits[0].email.as_deref(), Some("joe@example.net"));
}

#[test]
fn org_email_search_uses_the_local_part_and_waits_for_a_finished_domain() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let joe = json!({
        "Groups": [{
            "Type": "People",
            "Suggestions": [{
                "DisplayName": "Joe",
                "EmailAddresses": ["joe@example.net"],
                "Id": "joe-mail-id",
                "PeopleSubtype": "ImplicitContact"
            }]
        }]
    });
    let full = SharedCanned::ok(vec![joe.clone(), json!([])]);
    let full_requests = Arc::clone(&full.requests);
    let hits = runtime
        .block_on(search_org_directory_people(
            full,
            &AccountId("teams-org".into()),
            SearchIdentity {
                user_id: "me-aad-id".into(),
                tenant_id: "tenant-id".into(),
            },
            "joe@example.net",
        ))
        .expect("full address");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "joe-mail-id");
    assert_eq!(hits[0].email.as_deref(), Some("joe@example.net"));
    let asked = full_requests.lock().unwrap();
    assert!(
        asked.iter().any(|req| {
            req.body.as_ref().is_some_and(|body| {
                body["EntityRequests"].as_array().is_some_and(|entities| {
                    entities
                        .iter()
                        .any(|entity| entity["Query"]["QueryString"].as_str() == Some("joe@"))
                })
            })
        }),
        "suggestions must ask for the local part, got {asked:?}"
    );

    let partial = SharedCanned::ok(vec![joe]);
    let partial_requests = Arc::clone(&partial.requests);
    runtime
        .block_on(search_org_directory_people(
            partial,
            &AccountId("teams-org".into()),
            SearchIdentity {
                user_id: "me-aad-id".into(),
                tenant_id: "tenant-id".into(),
            },
            "joe@example.n",
        ))
        .expect("unfinished domain");
    let partial_asked = partial_requests.lock().unwrap();
    assert!(
        partial_asked
            .iter()
            .all(|req| !req.url.contains("externalsearchv3")),
        "an unfinished domain must not call external search, got {partial_asked:?}"
    );
}

#[test]
fn org_library_chat_opens_directory_person_via_create_one_to_one() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "location": "https://emea.ng.msg.teams.microsoft.com/v1/threads/19%3Acanonical-server-id%40unq.gbl.spaces"
    })]);
    let requests = Arc::clone(&transport.requests);
    let identity = SearchIdentity {
        user_id: "me-aad-id".into(),
        tenant_id: "tenant-id".into(),
    };
    let live = OrgChatsvcDirectoryTransport::new(transport, identity, "me-aad-id", "emea");
    let mut provider = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_live_directory(runtime.handle().clone(), Arc::new(live));
    let person = DirectoryPerson {
        id: "grace-id".into(),
        account_id: AccountId("teams-org".into()),
        display_name: "Grace Hopper".into(),
        email: Some("grace@contoso.example".into()),
    };

    let (conversation, participant) = provider
        .open_directory_person(&person)
        .expect("connected Org open must resolve canonical 1:1 Conversation");

    assert_eq!(conversation.id, "19:canonical-server-id@unq.gbl.spaces");
    assert_eq!(conversation.kind, ConversationKind::Direct);
    assert_eq!(conversation.title, "Grace Hopper");
    assert_eq!(participant.id, "grace-id");
    assert_eq!(participant.email.as_deref(), Some("grace@contoso.example"));
    let urls = requests.lock().unwrap();
    assert!(
        urls.iter().any(|req| {
            req.url
                .contains("teams.cloud.microsoft/api/chatsvc/emea/v1/threads")
        }),
        "expected ThreadMembers::create_one_to_one POST, got {urls:?}"
    );
}

#[test]
fn org_library_chat_open_error_never_fabricates_offline_conversation_id() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::with_status(503, json!({ "error": "chatsvc unavailable" }));
    let identity = SearchIdentity {
        user_id: "me-aad-id".into(),
        tenant_id: "tenant-id".into(),
    };
    let live = OrgChatsvcDirectoryTransport::new(transport, identity, "me-aad-id", "emea");
    let mut provider = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_live_directory(runtime.handle().clone(), Arc::new(live));
    let person = DirectoryPerson {
        id: "grace-id".into(),
        account_id: AccountId("teams-org".into()),
        display_name: "Grace Hopper".into(),
        email: Some("grace@contoso.example".into()),
    };

    let err = provider
        .open_directory_person(&person)
        .expect_err("failed live create_one_to_one must error instead of fabricating an id");
    assert!(
        err.message.contains("503"),
        "expected HTTP 503 error, got {}",
        err.message
    );
    assert!(
        provider.list_conversations().expect("list").is_empty(),
        "must never insert a fabricated offline conversation on failure"
    );
}

struct NoopSessionTransport;

impl session::Transport for NoopSessionTransport {
    fn check(&self) -> session::BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        _app: session::App,
        _with_events: bool,
    ) -> session::BoxFuture<'_, session::Result<Option<session::OpenedTab>>> {
        Box::pin(async { Ok(None) })
    }

    fn wake(&self, _app: session::App) -> session::BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(
        &self,
        _: &'static [session::App],
    ) -> session::BoxFuture<'_, session::Result<session::Diagnosis>> {
        Box::pin(async { Ok(session::Diagnosis::default()) })
    }
}

#[test]
fn org_session_directory_transport_wires_into_org_library_chat() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let session = runtime
        .block_on(session::Session::with_transport(
            Arc::new(NoopSessionTransport),
            session::SessionConfig::for_app(),
        ))
        .expect("org session");
    let identity = SearchIdentity {
        user_id: "me-aad-id".into(),
        tenant_id: "tenant-id".into(),
    };
    let live = OrgSessionDirectoryTransport::new(session, identity);
    let provider = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_live_directory(runtime.handle().clone(), Arc::new(live));

    let hits = provider
        .search_directory_people("   ")
        .expect("blank query should short-circuit without network call");
    assert!(hits.is_empty());
}

struct ScriptedOrgTab {
    answers: Arc<Mutex<VecDeque<Value>>>,
}

impl ScriptedOrgTab {
    fn answering(answers: Vec<Value>) -> Arc<Self> {
        Arc::new(Self {
            answers: Arc::new(Mutex::new(answers.into())),
        })
    }
}

impl session::Transport for ScriptedOrgTab {
    fn check(&self) -> session::BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        app: session::App,
        _with_events: bool,
    ) -> session::BoxFuture<'_, session::Result<Option<session::OpenedTab>>> {
        let answers = Arc::clone(&self.answers);
        Box::pin(async move {
            if app != session::App::Teams {
                return Ok(None);
            }
            let session::TabChannel {
                control,
                mut commands,
                ..
            } = session::TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(command) = commands.recv().await {
                    if command.method != "Runtime.evaluate" {
                        command.respond(Ok(json!({})));
                        continue;
                    }
                    let expression = command.params["expression"].as_str().unwrap_or("");
                    if expression.contains("regionGtms") {
                        command.respond(Ok(json!({"result": {"value": {
                            "status": 0,
                            "commercialOrigin": false
                        }}})));
                        continue;
                    }
                    let next = answers.lock().expect("answers").pop_front();
                    match next {
                        Some(value) => {
                            command.respond(Ok(json!({"result": {"value": value}})));
                        }
                        None => command.respond(Ok(json!({}))),
                    }
                }
            });
            Ok(Some((control, None)))
        })
    }

    fn wake(&self, _app: session::App) -> session::BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(
        &self,
        _: &'static [session::App],
    ) -> session::BoxFuture<'_, session::Result<session::Diagnosis>> {
        Box::pin(async { Ok(session::Diagnosis::default()) })
    }
}

#[tokio::test]
async fn org_session_attach_fetches_the_first_page_on_the_live_transport() {
    let tab = ScriptedOrgTab::answering(vec![
        json!({"results": [{"status": 200, "body": {
            "conversations": [{
                "id": "19:ada_me@unq.gbl.spaces",
                "threadProperties": {
                    "productThreadType": "OneToOneChat",
                    "topic": "Ada Lovelace"
                },
                "properties": { "alerts": "0" },
                "lastMessage": { "content": "hello", "imdisplayname": "Ada Lovelace" },
                "members": [
                    { "id": "8:orgid:signed-in-guid" },
                    { "id": "8:orgid:ada-guid" }
                ]
            }],
            "_metadata": { "backwardLink": "https://chatsvc.test/older" }
        }}]}),
        json!({"results": [{"status": 200, "body": {"value": [{
            "mri": "8:orgid:ada-guid",
            "objectId": "ada-guid",
            "email": "ada@example.com"
        }]}}]}),
    ]);
    let session = session::Session::with_transport(tab, session::SessionConfig::default())
        .await
        .expect("org session");
    let identity = SearchIdentity {
        user_id: "signed-in-guid".into(),
        tenant_id: "tenant-id".into(),
    };

    let provider = TeamsOrgLibraryChat::attach_live_session(
        session,
        AccountId("teams-org".into()),
        identity,
        "Joe Example",
    )
    .await
    .expect("live Org attach fetches page 1");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert_eq!(
        listed[0].direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
    assert!(provider.has_older_conversations());
    let hits = provider
        .search_directory_people("   ")
        .expect("directory search stays on the same session identity");
    assert!(hits.is_empty());
}

#[tokio::test]
async fn org_identity_comes_from_the_teams_tenant_list_when_graph_is_not_granted() {
    let tab = ScriptedOrgTab::answering(vec![
        json!({
            "noToken": true,
            "refreshError": "the app is not granted https://graph.microsoft.com/User.Read"
        }),
        json!({"results": [{"status": 200, "body": [{
            "tenantId": "tenant-id",
            "userId": "signed-in-guid",
            "tenantName": "Example Corp"
        }]}]}),
    ]);
    let session = session::Session::with_transport(tab, session::SessionConfig::default())
        .await
        .expect("org session");

    let (identity, _) = resolve_org_search_identity(&session)
        .await
        .expect("identity without Graph");

    assert_eq!(identity.user_id, "signed-in-guid");
    assert_eq!(identity.tenant_id, "tenant-id");
}

fn personal_provider(
    runtime: &tokio::runtime::Runtime,
    transport: SharedCanned,
) -> TeamsPersonalLibraryChat {
    TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
        .with_my_user_id("8:live:me")
        .with_live_page_fetch(
            runtime.handle().clone(),
            Arc::new(PersonalChatsvcPageFetchTransport::new(transport)),
        )
}

fn federated_person() -> DirectoryPerson {
    DirectoryPerson {
        id: "8:orgid:ada-id".into(),
        account_id: AccountId("teams-personal".into()),
        display_name: "Ada Lovelace".into(),
        email: Some("ada@contoso.example".into()),
    }
}

fn chat_row(id: &str, members: &[&str]) -> Value {
    let members: Vec<Value> = members.iter().map(|mri| json!({ "mri": mri })).collect();
    json!({
        "id": id, "threadType": "chat", "chatType": "chat", "isOneOnOne": false,
        "hidden": true, "title": null, "creator": "8:live:me", "members": members,
        "isLastMessageFromMe": false,
    })
}

#[test]
fn personal_open_creates_the_chat_at_teams_and_takes_its_id() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    // A group with the same person is no 1:1 with them.
    let group = chat_row(
        "19:group@thread.v2",
        &["8:live:me", "8:orgid:ada-id", "8:live:bob"],
    );
    let other = json!({
        "id": "19:uni01_bob@thread.v2", "isOneOnOne": true, "isLastMessageFromMe": true,
        "lastMessage": { "from": "8:live:me" },
        "members": [{ "mri": "8:live:me" }, { "mri": "8:live:bob" }],
    });
    let transport = SharedCanned::ok(vec![
        json!({ "chats": [group, other] }),
        json!({
            "location": "https://msgapi.teams.live.com:444/v1/threads/19:new@thread.v2",
            "value": { "threadId": "19:new@thread.v2" },
        }),
    ]);
    let requests = Arc::clone(&transport.requests);
    let mut provider = personal_provider(&runtime, transport);

    let (conversation, participant) = provider
        .open_directory_person(&federated_person())
        .expect("Teams created the chat");

    assert_eq!(conversation.id, "19:new@thread.v2");
    assert_eq!(conversation.context, ContextKind::Personal);
    assert_eq!(conversation.kind, ConversationKind::Direct);
    assert_eq!(
        conversation.direct_participant_id.as_deref(),
        Some("ada-id")
    );
    assert_eq!(
        conversation.direct_participant_email.as_deref(),
        Some("ada@contoso.example")
    );
    assert_eq!(participant.id, "8:orgid:ada-id");
    let requests = requests.lock().unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(
        requests[1].url,
        "https://teams.live.com/api/groups/v1/threads"
    );
    assert_eq!(
        requests[1].body,
        Some(json!({
            "members": [
                { "id": "8:live:me", "role": "Admin" },
                { "id": "8:orgid:ada-id", "role": "Admin" },
            ],
            "properties": {
                "threadType": "chat",
                "chatFilesIndexId": 2,
                "fixedRoster": true,
                "uniquerosterthread": true,
            },
        }))
    );
}

/// Teams does not mark the new chat as the only one, so a second opening must find the first.
#[test]
fn personal_open_takes_the_chat_that_is_already_there() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let pair = ["8:live:me", "8:orgid:ada-id"];
    let made = chat_row("19:made@thread.v2", &pair);
    let mut real = chat_row("19:uni01_ada@thread.v2", &pair);
    real["isOneOnOne"] = json!(true);
    // Some rows name only the other member.
    let mut peer_only = chat_row("19:uni01_peer@thread.v2", &["8:orgid:ada-id"]);
    peer_only["isOneOnOne"] = json!(true);
    for (rows, expected) in [
        (vec![made.clone()], "19:made@thread.v2"),
        (vec![made, real], "19:uni01_ada@thread.v2"),
        (vec![peer_only], "19:uni01_peer@thread.v2"),
    ] {
        let transport = SharedCanned::ok(vec![json!({ "chats": rows })]);
        let requests = Arc::clone(&transport.requests);
        let mut provider = personal_provider(&runtime, transport);

        let (conversation, _) = provider
            .open_directory_person(&federated_person())
            .expect("the chat is there");

        assert_eq!(conversation.id, expected);
        assert_eq!(requests.lock().unwrap().len(), 1, "nothing is created");
    }
}

#[test]
fn personal_open_that_teams_refuses_is_an_error_and_invents_no_chat() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let transport = SharedCanned::with_status(403, json!({ "message": "refused" }));
    transport.answers.lock().unwrap().push_front((
        200,
        json!({ "chats": [chat_row("19:bob@thread.v2", &["8:live:me", "8:live:bob"])] }),
    ));
    let mut provider = personal_provider(&runtime, transport);

    provider
        .open_directory_person(&federated_person())
        .expect_err("a refused chat must not open");
}

#[test]
fn personal_open_of_an_address_without_a_teams_account_asks_teams_nothing() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let transport = SharedCanned::ok(Vec::new());
    let requests = Arc::clone(&transport.requests);
    let mut provider = personal_provider(&runtime, transport);
    let person = DirectoryPerson {
        id: "nobody@example.test".into(),
        ..federated_person()
    };

    provider
        .open_directory_person(&person)
        .expect_err("an address without an account has no chat");

    assert!(requests.lock().unwrap().is_empty());
}
