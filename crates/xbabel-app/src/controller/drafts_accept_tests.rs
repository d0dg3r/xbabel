//! Accepting a chat **DraftProposal** prefills only its own **Conversation** (audit B7).

use super::*;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextFilter, ContextKind, ConversationKind,
    ConversationSummary, DraftProposal, DraftProposalKind, ProviderError, ProviderKind,
    SessionHealth,
};
use xbabel_store::{AccountConfig, BabelfishConfig, DraftStore, HubConfig, SqliteHubStore};

struct OneConversation;

impl ChatProvider for OneConversation {
    fn account_id(&self) -> &AccountId {
        static ID: std::sync::OnceLock<AccountId> = std::sync::OnceLock::new();
        ID.get_or_init(|| AccountId("teams:org:1".into()))
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(vec![ConversationSummary {
            id: "ada".into(),
            account_id: AccountId("teams:org:1".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }])
    }
    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }
    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn reply(id: &str, conversation: &str) -> DraftProposal {
    DraftProposal {
        id: id.into(),
        kind: DraftProposalKind::ChatReply,
        context_id: ContextKind::Work,
        account_id: AccountId("teams:org:1".into()),
        conversation_id: Some(conversation.into()),
        body: format!("Antwort an {conversation}"),
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    }
}

fn hub_with(drafts: &[DraftProposal]) -> HubController {
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    for draft in drafts {
        store.create_draft(draft).expect("draft");
    }
    let config = HubConfig {
        babelfish: BabelfishConfig {
            enabled: true,
            ..BabelfishConfig::default()
        },
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(OneConversation));
    hub.refresh_live_inbox();
    hub.set_context_filter(ContextFilter::Work);
    hub
}

#[test]
fn a_chat_draft_whose_conversation_cannot_open_leaves_the_composer_empty_and_stays() {
    let mut hub = hub_with(&[reply("draft-ghost", "ghost")]);
    hub.open_conversation("ada").expect("open ada");

    assert!(hub.accept_draft("draft-ghost").is_err());

    assert!(
        hub.take_composer_prefill().is_none(),
        "the text must not land in the open Conversation"
    );
    let left: Vec<String> = hub
        .list_drafts_for_active_context()
        .expect("list")
        .into_iter()
        .map(|draft| draft.id)
        .collect();
    assert_eq!(left, vec!["draft-ghost".to_string()]);
}

#[test]
fn a_chat_draft_for_a_known_conversation_prefills_that_conversation() {
    let mut hub = hub_with(&[reply("draft-ada", "ada")]);

    hub.accept_draft("draft-ada").expect("accept");

    let prefill = hub.take_composer_prefill().expect("prefill");
    assert_eq!(prefill.conversation_id.as_deref(), Some("ada"));
    assert_eq!(prefill.body, "Antwort an ada");
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.clone()),
        Some("ada".to_string())
    );
    assert!(hub.take_event_editor_prefill().is_none());
    assert_eq!(hub.section(), HubSection::Chats);
    assert!(
        hub.list_drafts_for_active_context()
            .expect("list after accept")
            .is_empty()
    );
}
