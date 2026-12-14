//! The one chat action pair (ADR-0038): a Provider without it starts nothing and finishes nothing.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use xbabel_core::{
    AccountId, ChatAction, ChatLine, ChatProvider, ConversationSummary, ProviderError, ResultWaker,
    SessionHealth,
};

struct NoActionPair {
    account_id: AccountId,
}

impl ChatProvider for NoActionPair {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(Vec::new())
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

#[test]
fn a_provider_without_the_action_pair_starts_no_send_and_finishes_nothing() {
    let mut chat = NoActionPair {
        account_id: AccountId("stub".into()),
    };

    let ticket = chat.begin_chat_action(ChatAction::SendText {
        conversation_id: "19:ada@unq.gbl.spaces".into(),
        text: "hi".into(),
    });

    assert_eq!(ticket, None);
    assert!(chat.take_finished_chat_actions().is_empty());
}

#[test]
fn a_provider_without_the_action_pair_takes_a_result_waker_and_never_calls_it() {
    let mut chat = NoActionPair {
        account_id: AccountId("stub".into()),
    };
    let wakes = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&wakes);

    chat.set_result_waker(ResultWaker::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    }));
    let _ = chat.begin_chat_action(ChatAction::MarkRead {
        conversation_id: "19:ada@unq.gbl.spaces".into(),
    });

    assert_eq!(wakes.load(Ordering::SeqCst), 0);
}
