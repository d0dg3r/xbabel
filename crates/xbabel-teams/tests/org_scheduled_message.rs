//! Org ScheduledMessage create/cancel via chatsvc. Teams holds the clock.
//! No browser, no tokens on disk. DraftProposal stays Babelfish-only.

use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::json;
use session::{ApiResponse, Method, Request};
use xbabel_core::AccountId;
use xbabel_teams::org_chat::{cancel_org_scheduled_message, create_org_scheduled_message};

const SEND_AT_EPOCH_SECS: i64 = 1_791_784_800;
const SEND_AT_MILLIS: &str = "1791784800000";

/// Fake transport: POST succeeds; subsequent GET list returns the posted draft.
struct EchoList {
    thread_id: String,
    content: String,
    requests: Mutex<Vec<Request>>,
    posted_client_message_id: Mutex<Option<String>>,
}

impl EchoList {
    fn new(thread_id: &str, content: &str) -> Self {
        Self {
            thread_id: thread_id.to_string(),
            content: content.to_string(),
            requests: Mutex::new(Vec::new()),
            posted_client_message_id: Mutex::new(None),
        }
    }
}

impl MessageTransport for &EchoList {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request.clone());
        match request.method {
            Method::Post => {
                let client_id = request.body.as_ref().unwrap()["message"]["clientmessageid"]
                    .as_str()
                    .unwrap()
                    .to_owned();
                *self.posted_client_message_id.lock().unwrap() = Some(client_id);
                Ok(ApiResponse {
                    status: 201,
                    body: json!({"OriginalArrivalTime": 1}),
                    retry_after: None,
                })
            }
            Method::Get => {
                let client_id = self
                    .posted_client_message_id
                    .lock()
                    .unwrap()
                    .clone()
                    .unwrap_or_default();
                Ok(ApiResponse {
                    status: 200,
                    body: json!({"drafts": [{
                        "id": "d1",
                        "clientmessageid": client_id,
                        "content": self.content,
                        "innerThreadId": self.thread_id,
                        "draftType": "ScheduledDraft",
                        "draftDetails": {"sendAt": SEND_AT_MILLIS},
                        "properties": {},
                    }]}),
                    retry_after: None,
                })
            }
            _ => Ok(ApiResponse {
                status: 200,
                body: json!({}),
                retry_after: None,
            }),
        }
    }
}

#[tokio::test]
async fn creates_scheduled_message_on_org_conversation_via_chatsvc() {
    let transport = EchoList::new("19:ada_me@unq.gbl.spaces", "hello later");

    let created = create_org_scheduled_message(
        &transport,
        &AccountId("teams-org".into()),
        "19:ada_me@unq.gbl.spaces",
        "hello later",
        SEND_AT_EPOCH_SECS,
        "Arbeit",
        "emea",
    )
    .await
    .expect("create ScheduledMessage on Conversation should succeed");

    assert_eq!(created.id, "d1");
    assert_eq!(created.account_id, AccountId("teams-org".into()));
    assert_eq!(
        created.conversation_or_channel_id,
        "19:ada_me@unq.gbl.spaces"
    );
    assert_eq!(created.body, "hello later");
    assert_eq!(created.send_at_epoch_secs, SEND_AT_EPOCH_SECS);

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests[0].method, Method::Post);
    assert_eq!(
        requests[0].url,
        "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/drafts"
    );
    let body = requests[0].body.as_ref().expect("post body");
    assert_eq!(body["draftType"], "ScheduledDraft");
    assert_eq!(body["draftDetails"]["sendAt"], SEND_AT_MILLIS);
    assert_eq!(body["innerThreadId"], "19:ada_me@unq.gbl.spaces");
    assert_eq!(body["message"]["imdisplayname"], "Arbeit");
}

#[tokio::test]
async fn creates_scheduled_message_on_org_channel_via_chatsvc() {
    let transport = EchoList::new("19:channel-general@thread.tacv2", "channel later");

    let created = create_org_scheduled_message(
        &transport,
        &AccountId("teams-org".into()),
        "19:channel-general@thread.tacv2",
        "channel later",
        SEND_AT_EPOCH_SECS,
        "Arbeit",
        "emea",
    )
    .await
    .expect("create ScheduledMessage on Channel should succeed");

    assert_eq!(created.id, "d1");
    assert_eq!(
        created.conversation_or_channel_id,
        "19:channel-general@thread.tacv2"
    );
    assert_eq!(created.body, "channel later");

    let requests = transport.requests.lock().unwrap().clone();
    let body = requests[0].body.as_ref().expect("post body");
    assert_eq!(body["innerThreadId"], "19:channel-general@thread.tacv2");
    assert_eq!(body["draftType"], "ScheduledDraft");
    assert_eq!(body["draftDetails"]["sendAt"], SEND_AT_MILLIS);
}

#[tokio::test]
async fn cancels_scheduled_message_before_send_via_chatsvc() {
    let transport = EchoList::new("19:ada_me@unq.gbl.spaces", "unused");

    cancel_org_scheduled_message(&transport, "d/1", "emea")
        .await
        .expect("cancel ScheduledMessage should succeed");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Delete);
    assert_eq!(
        requests[0].url,
        "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/drafts/d%2F1"
    );
}

#[test]
fn draft_proposal_is_not_a_scheduled_message_on_org_chat() {
    use xbabel_core::{
        ChatProvider, ContextKind, DraftProposal, DraftProposalKind, ScheduledMessage,
    };
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_display_name("Arbeit");

    let err = chat
        .create_scheduled_message("19:ada_me@unq.gbl.spaces", "later", SEND_AT_EPOCH_SECS)
        .expect_err("sync create must not invent a Hub send clock");
    assert!(
        err.message.contains("chatsvc") || err.message.contains("Send-Uhr"),
        "unexpected: {}",
        err.message
    );

    let scheduled = ScheduledMessage {
        id: "d/from-chatsvc".into(),
        account_id: AccountId("teams-org".into()),
        conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
        body: "later".into(),
        send_at_epoch_secs: SEND_AT_EPOCH_SECS,
    };
    chat.remember_scheduled_message(scheduled.clone());
    assert_eq!(chat.scheduled_messages().len(), 1);

    // Babelfish DraftProposal is a separate type and never lands in the Teams schedule.
    let draft = DraftProposal {
        id: "draft-1".into(),
        kind: DraftProposalKind::ChatReply,
        context_id: ContextKind::Work,
        account_id: AccountId("teams-org".into()),
        conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
        body: "babelfish suggestion".into(),
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    };
    assert_ne!(draft.id, scheduled.id);
    assert!(
        !chat
            .scheduled_messages()
            .iter()
            .any(|row| row.id == draft.id || row.body == draft.body),
        "DraftProposal must not become a ScheduledMessage"
    );
    let _: ScheduledMessage = scheduled;
}

#[test]
fn cancel_removes_scheduled_message_from_org_chat_provider() {
    use xbabel_core::{ChatProvider, ScheduledMessage};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new());
    let created = ScheduledMessage {
        id: "d/channel".into(),
        account_id: AccountId("teams-org".into()),
        conversation_or_channel_id: "19:channel-general@thread.tacv2".into(),
        body: "channel later".into(),
        send_at_epoch_secs: SEND_AT_EPOCH_SECS,
    };
    chat.remember_scheduled_message(created.clone());
    chat.cancel_scheduled_message(&created.id)
        .expect("cancel before send");
    assert!(
        chat.scheduled_messages().is_empty(),
        "cancel must remove the ScheduledMessage"
    );
}

#[tokio::test]
async fn a_scheduled_message_keeps_its_lines() {
    let transport = EchoList::new("19:ada_me@unq.gbl.spaces", "one<br>two");

    let created = create_org_scheduled_message(
        &transport,
        &AccountId("teams-org".into()),
        "19:ada_me@unq.gbl.spaces",
        "one\ntwo",
        SEND_AT_EPOCH_SECS,
        "Arbeit",
        "emea",
    )
    .await
    .expect("create ScheduledMessage");

    let requests = transport.requests.lock().unwrap().clone();
    let body = requests[0].body.as_ref().expect("post body");
    assert_eq!(body["message"]["content"], "one<br>two");
    assert_eq!(created.body, "one\ntwo");
}
