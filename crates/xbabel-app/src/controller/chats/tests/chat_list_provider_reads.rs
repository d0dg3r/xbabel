//! The chat list orders **Conversation**s on every frame. Each **Provider** read can take a lock,
//! so ordering reads each **Conversation**'s pin and activity a fixed number of times.

use super::*;
use std::cell::Cell;
use std::rc::Rc;

const CONVERSATIONS: usize = 50;
const NEWEST: i64 = 1_000_000_000;

struct CountingReads {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    activity_reads: Rc<Cell<usize>>,
    pin_reads: Rc<Cell<usize>>,
}

impl ChatProvider for CountingReads {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
        Ok(self.conversations.clone())
    }

    fn latest_messages(
        &self,
        _conversation_id: &str,
    ) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(
        &mut self,
        _conversation_id: &str,
        _text: &str,
    ) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn conversation_pinned(&self, conversation_id: &str) -> bool {
        self.pin_reads.set(self.pin_reads.get() + 1);
        conversation_id.ends_with('0')
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.activity_reads.set(self.activity_reads.get() + 1);
        let n: i64 = conversation_id.trim_start_matches("19:c").parse().ok()?;
        Some(NEWEST - (n * 7919) % 1000)
    }
}

#[test]
fn ordering_the_chat_list_reads_each_conversation_at_most_three_times() {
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
    let activity_reads = Rc::new(Cell::new(0));
    let pin_reads = Rc::new(Cell::new(0));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(CountingReads {
        account_id: org.clone(),
        conversations: (0..CONVERSATIONS)
            .map(|n| direct_summary(&org, &format!("19:c{n}"), ContextKind::Work, 0))
            .collect(),
        activity_reads: activity_reads.clone(),
        pin_reads: pin_reads.clone(),
    }));
    hub.refresh_live_inbox();
    activity_reads.set(0);
    pin_reads.set(0);

    let listed = hub.visible_conversations().len();

    assert_eq!(listed, CONVERSATIONS);
    assert!(
        activity_reads.get() <= 3 * CONVERSATIONS,
        "activity reads: {}",
        activity_reads.get()
    );
    assert!(
        pin_reads.get() <= 3 * CONVERSATIONS,
        "pin reads: {}",
        pin_reads.get()
    );
}
