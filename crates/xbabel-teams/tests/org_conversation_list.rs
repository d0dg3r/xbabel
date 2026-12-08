//! Org Conversation list from chatsvc — no browser, no tokens on disk.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ContextKind, ConversationKind};
use xbabel_teams::org_chat::list_org_conversations;

struct Canned {
    answers: Mutex<VecDeque<Value>>,
}

impl MessageTransport for &Canned {
    async fn send(&self, _request: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
            retry_after: None,
        })
    }
}

#[derive(Clone)]
struct SharedCanned(Arc<Canned>);

impl MessageTransport for SharedCanned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let canned = &*self.0;
        MessageTransport::send(&canned, request).await
    }
}

#[tokio::test]
async fn lists_org_conversation_summaries_from_chatsvc_without_browser() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "threadProperties": {
                        "productThreadType": "OneToOneChat",
                        "topic": "Ada Lovelace"
                    },
                    "properties": { "alerts": "2" },
                    "lastMessage": {
                        "content": "Ship the hub",
                        "imdisplayname": "Ada Lovelace"
                    }
                }],
                "_metadata": {}
            })]
            .into(),
        ),
    };

    let summaries = list_org_conversations(&transport, &AccountId("teams-org".into()), "emea")
        .await
        .expect("Org list should succeed on a fake MessageTransport");

    assert_eq!(summaries.len(), 1);
    let row = &summaries[0];
    assert_eq!(row.id, "19:ada_me@unq.gbl.spaces");
    assert_eq!(row.account_id, AccountId("teams-org".into()));
    assert_eq!(row.context, ContextKind::Work);
    assert_eq!(row.kind, ConversationKind::Direct);
    assert_eq!(row.title, "Ada Lovelace");
    assert_eq!(row.unread_count, 2);
    assert_eq!(row.latest_line, "Ship the hub");
    assert!(row.presence.is_none());
}

#[tokio::test]
async fn org_library_chat_provider_lists_cached_summaries() {
    use xbabel_core::{ChatProvider, SessionHealth};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "threadProperties": {
                        "productThreadType": "OneToOneChat",
                        "topic": "Ada Lovelace"
                    },
                    "properties": { "alerts": "2" },
                    "lastMessage": { "content": "Ship the hub" }
                }],
                "_metadata": {}
            })]
            .into(),
        ),
    };

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        SharedCanned(Arc::new(transport)),
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("fetch Org library chat");

    assert_eq!(provider.account_id(), &AccountId("teams-org".into()));
    assert_eq!(provider.session_health(), SessionHealth::Connected);
    let listed = provider.list_conversations().expect("ChatProvider list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].title, "Ada Lovelace");
    assert_eq!(listed[0].context, ContextKind::Work);
}

#[tokio::test]
async fn org_list_keeps_a_meeting_chat_and_skips_channels() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [
                    {
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": {
                            "productThreadType": "OneToOneChat",
                            "topic": "Ada Lovelace"
                        },
                        "properties": { "alerts": "1" },
                        "lastMessage": { "content": "hi" }
                    },
                    {
                        "id": "19:channel@thread.skype",
                        "threadProperties": { "threadType": "topic", "topic": "General" },
                        "properties": { "alerts": "4" },
                        "lastMessage": { "content": "stand-up" }
                    },
                    {
                        "id": "19:meet@thread.v2",
                        "threadProperties": {
                            "productThreadType": "Meeting",
                            "topic": "Sprint"
                        },
                        "properties": { "alerts": "1" },
                        "lastMessage": { "content": "notes" }
                    }
                ],
                "_metadata": {}
            })]
            .into(),
        ),
    };

    let summaries = list_org_conversations(&transport, &AccountId("teams-org".into()), "emea")
        .await
        .expect("list");
    assert_eq!(summaries.len(), 2);
    assert_eq!(summaries[0].id, "19:ada_me@unq.gbl.spaces");
    assert_eq!(summaries[0].kind, ConversationKind::Direct);
    assert_eq!(summaries[1].id, "19:meet@thread.v2");
    assert_eq!(summaries[1].kind, ConversationKind::MeetingChat);
    assert_eq!(summaries[1].title, "Sprint");
}

#[test]
fn awaiting_listings_is_offline_until_library_fetch_fills() {
    use xbabel_core::{AccountId, ChatProvider, SessionHealth};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let chat = TeamsOrgLibraryChat::awaiting_listings(AccountId("teams-org".into()));
    assert_eq!(chat.session_health(), SessionHealth::Offline);
    assert!(chat.list_conversations().unwrap().is_empty());
}

#[tokio::test]
async fn org_conversation_unread_uses_consumption_horizon_when_alerts_is_not_a_count() {
    use xbabel_core::ChatProvider;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let transport = Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [
                        {
                            "id": "19:ada_me@unq.gbl.spaces",
                            "threadProperties": {
                                "productThreadType": "OneToOneChat",
                                "topic": "Ada Lovelace"
                            },
                            "properties": {
                                "alerts": "on",
                                "consumptionhorizon": "1700000000000;1700000000000;0"
                            },
                            "lastMessage": {
                                "content": "new message",
                                "originalarrivaltime": "2026-12-06T01:40:08.052Z",
                                "from": "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/contacts/8:orgid:ada"
                            }
                        },
                        {
                            "id": "19:bob_me@unq.gbl.spaces",
                            "threadProperties": {
                                "productThreadType": "OneToOneChat",
                                "topic": "Bob Example"
                            },
                            "properties": {
                                "alerts": "on",
                                "consumptionhorizon": "1700000000000;1700000000000;0"
                            },
                            "lastMessage": {
                                "content": "my reply",
                                "originalarrivaltime": "2026-12-06T01:40:08.052Z",
                                "from": "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/contacts/8:orgid:me"
                            }
                        }
                    ],
                    "_metadata": {}
                }),
                json!({"value": []}),
            ]
            .into(),
        ),
    };

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        SharedCanned(Arc::new(transport)),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("fetch Org library chat");

    let listed = provider.list_conversations().expect("list");
    assert_eq!(listed[0].unread_count, 1);
    assert_eq!(listed[1].unread_count, 0);
}

async fn org_provider_for_one_direct(
    properties: Value,
    last_arrival: &str,
) -> xbabel_teams::org_chat::TeamsOrgLibraryChat {
    let transport = SharedCanned(Arc::new(Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                    "properties": properties,
                    "lastMessage": { "content": "hi", "imdisplayname": "Ada", "originalarrivaltime": last_arrival }
                }]
            })]
            .into(),
        ),
    }));
    xbabel_teams::org_chat::TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page")
}

#[tokio::test]
async fn org_listing_hides_a_chat_deleted_in_teams() {
    use xbabel_core::ChatProvider;

    // Teams «Chat löschen» stamps clearHistoryTime with the last message's arrival (ms).
    let provider = org_provider_for_one_direct(
        json!({ "clearHistoryTime": "1785499262000" }),
        "2026-07-31T12:01:02.0000000Z",
    )
    .await;

    assert!(provider.conversation_hidden("19:ada_me@unq.gbl.spaces"));
}

#[tokio::test]
async fn org_listing_shows_a_deleted_chat_again_after_a_new_message() {
    use xbabel_core::ChatProvider;

    let provider = org_provider_for_one_direct(
        json!({ "clearHistoryTime": "1785499262000" }),
        "2026-08-01T09:00:00.0000000Z",
    )
    .await;

    assert!(!provider.conversation_hidden("19:ada_me@unq.gbl.spaces"));
}

#[tokio::test]
async fn org_listing_omits_an_empty_group_and_an_empty_direct() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [
                    {
                        "id": "19:empty-group@thread.v2",
                        "threadProperties": { "productThreadType": "Chat", "topic": "Planung" },
                        "properties": { "isemptyconversation": "True" }
                    },
                    {
                        "id": "19:empty-direct@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat" },
                        "properties": { "isemptyconversation": "True" }
                    },
                    {
                        "id": "19:talked@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "properties": { "isemptyconversation": "False" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }
                ]
            })]
            .into(),
        ),
    };

    let ids: Vec<_> = list_org_conversations(&transport, &AccountId("teams-org".into()), "emea")
        .await
        .expect("Org list")
        .into_iter()
        .map(|chat| chat.id)
        .collect();

    assert_eq!(ids, ["19:talked@unq.gbl.spaces"]);
}
