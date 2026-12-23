//! A Teams message with several lines in the **Hub**: the stream, the reply bar and the list.

use super::*;
use crate::controller::MessageActionKind;
use xbabel_teams::org_chat::{TeamsOrgLibraryChat, latest_org_messages};
use xbabel_teams::teams_engine::{chatsvc, session};

const ADA: &str = "19:ada_me@unq.gbl.spaces";

struct OneAnswer(serde_json::Value);

impl chatsvc::messages::MessageTransport for &OneAnswer {
    async fn send(&self, _: session::Request) -> chatsvc::Result<session::ApiResponse> {
        Ok(session::ApiResponse {
            status: 200,
            body: self.0.clone(),
            retry_after: None,
        })
    }
}

/// The lines the Teams **Provider** reads from one HTML message.
fn teams_lines(content: &str) -> Vec<ChatLine> {
    let transport = OneAnswer(serde_json::json!({
        "messages": [{ "id": "1000", "content": content, "messagetype": "RichText/Html" }],
        "_metadata": {}
    }));
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime")
        .block_on(latest_org_messages(&transport, ADA, "emea"))
        .expect("Org history")
}

/// A **Hub** with the Teams Org **Conversation** of Ada open on `content`.
fn hub_with_message(content: &str) -> HubController {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let row = ConversationSummary {
        id: ADA.into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    let chat = TeamsOrgLibraryChat::connected(org, vec![row]).with_conversation_messages(
        ADA,
        teams_lines(content),
        1000,
    );
    hub.attach_chat_provider(Box::new(chat));
    hub.refresh_live_inbox();
    hub.open_conversation(ADA).expect("open");
    hub.settle_open_history();
    hub
}

#[test]
fn opening_a_teams_conversation_shows_two_paragraphs_on_two_lines() {
    let hub = hub_with_message("<p>First point</p>\n<p>Second point</p>");

    let stream = hub.prepared_stream().expect("open stream");

    assert_eq!(stream.messages[0].body, "First point\nSecond point");
}

#[test]
fn a_reply_quotes_a_message_of_two_lines_on_one_line() {
    let mut hub = hub_with_message("<p>First point</p><p>Second point</p>");

    hub.run_open_message_action("1000", MessageActionKind::Reply)
        .expect("reply");

    let bar = hub.open_composer_bar().expect("reply bar");
    assert_eq!(bar.text, "Antwort an : First point Second point");
}

#[test]
fn a_live_message_of_two_lines_stays_one_line_in_the_list() {
    let mut hub = hub_with_message("<p>hi</p>");
    let event = chatsvc::MessageEvent {
        resource_type: "NewMessage".into(),
        kind: chatsvc::EventKind::NewMessage,
        conversation_id: Some(ADA.into()),
        message_id: Some("1001".into()),
        received_at: chrono::DateTime::UNIX_EPOCH,
    };

    hub.apply_org_realtime_message(
        &AccountId("teams-org".into()),
        &event,
        Some(ChatLine::plain("1001", "First point\nSecond point")),
    );

    let row = hub
        .cached_conversations
        .iter()
        .find(|row| row.id == ADA)
        .expect("row");
    assert_eq!(row.latest_line, "First point Second point");
}

#[test]
fn a_live_message_with_links_shows_their_labels_only_in_the_list() {
    let mut hub = hub_with_message("<p>hi</p>");
    let event = chatsvc::MessageEvent {
        resource_type: "NewMessage".into(),
        kind: chatsvc::EventKind::NewMessage,
        conversation_id: Some(ADA.into()),
        message_id: Some("1001".into()),
        received_at: chrono::DateTime::UNIX_EPOCH,
    };
    let line = teams_lines(
        "<p><a href=\"https://example.org/plan\">the plan</a> by \
         <a href=\"mailto:ada@example.org\">Ada</a></p>",
    )
    .remove(0);

    hub.apply_org_realtime_message(&AccountId("teams-org".into()), &event, Some(line));

    let row = hub
        .cached_conversations
        .iter()
        .find(|row| row.id == ADA)
        .expect("row");
    assert_eq!(row.latest_line, "the plan by Ada");
}
