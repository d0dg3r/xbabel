//! The in-call chat reads only **Hub** state (call-frame-budget 07).

use super::*;
use std::cell::Cell;

const ADA: &str = "19:ada_me@unq.gbl.spaces";

/// A **ChatProvider** that counts every message read the **Hub** asks of it.
struct CountingChat {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    reads: Rc<Cell<u32>>,
}

impl ChatProvider for CountingChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.conversations.clone())
    }

    fn has_conversation_list(&self) -> bool {
        true
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.reads.set(self.reads.get() + 1);
        Ok(vec![ChatLine::plain("m-1", "from the network")])
    }

    fn older_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.reads.set(self.reads.get() + 1);
        Err(ProviderError::unsupported("older_messages"))
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// A **Hub** whose active **Call** has the known **Conversation** with Ada, and the read counter.
fn call_with_counting_chat() -> (HubController, Rc<Cell<u32>>) {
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
    let reads = Rc::new(Cell::new(0));
    hub.attach_chat_provider(Box::new(CountingChat {
        account_id: org.clone(),
        conversations: vec![direct_summary(&org, ADA, ContextKind::Work, 0)],
        reads: Rc::clone(&reads),
    }));
    hub.refresh_live_inbox();
    hub.set_active_call_conversation(Some(ADA.into()));
    reads.set(0);
    (hub, reads)
}

#[test]
fn rendering_the_call_chat_many_times_asks_the_chat_provider_nothing() {
    let (hub, reads) = call_with_counting_chat();

    for _ in 0..30 {
        let _ = hub.call_chat_lines();
    }

    assert_eq!(reads.get(), 0);
}

/// A **ChatProvider** that loads the latest messages in the background and counts the starts.
struct BackgroundChat {
    counting: CountingChat,
    begins: Rc<Cell<u32>>,
}

impl ChatProvider for BackgroundChat {
    fn account_id(&self) -> &AccountId {
        self.counting.account_id()
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        self.counting.session_health()
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.counting.list_conversations()
    }

    fn has_conversation_list(&self) -> bool {
        true
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.counting.latest_messages(conversation_id)
    }

    fn begin_background_latest_messages(&self, _: &str) -> bool {
        self.begins.set(self.begins.get() + 1);
        true
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn the_call_conversation_becoming_known_starts_one_background_load() {
    let (mut hub, reads) = call_with_counting_chat();
    let begins = Rc::new(Cell::new(0));
    hub.attach_chat_provider(Box::new(BackgroundChat {
        counting: CountingChat {
            account_id: AccountId("teams-org".into()),
            conversations: Vec::new(),
            reads: Rc::clone(&reads),
        },
        begins: Rc::clone(&begins),
    }));

    for _ in 0..3 {
        hub.poll_call_chat_history();
    }

    assert_eq!((begins.get(), reads.get()), (1, 0));
}

#[test]
fn the_finished_first_load_shows_in_the_call_chat() {
    let (mut hub, _org) = hub_with_org_call_and_chats();
    hub.place_call(ADA).expect("call");
    assert!(hub.call_chat_lines().is_empty());

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while hub.call_chat_lines().is_empty() && std::time::Instant::now() < deadline {
        hub.poll_call_chat_history();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    let bodies: Vec<String> = hub.call_chat_lines().into_iter().map(|l| l.body).collect();
    assert_eq!(bodies, vec!["hi".to_string()]);
}

#[test]
fn a_live_message_of_the_call_conversation_shows_without_a_fetch() {
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

    let (mut hub, reads) = call_with_counting_chat();
    hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
        account_id: AccountId("teams-org".into()),
        event: MessageEvent {
            resource_type: "NewMessage".into(),
            kind: EventKind::NewMessage,
            conversation_id: Some(ADA.into()),
            message_id: Some("m-live".into()),
            received_at: chrono::DateTime::from_timestamp(1_765_440_000, 0).expect("time"),
        },
        line: Some(ChatLine::plain("m-live", "live during the call")),
    });

    let bodies: Vec<String> = hub.call_chat_lines().into_iter().map(|l| l.body).collect();
    assert_eq!(
        (bodies, reads.get()),
        (vec!["live during the call".to_string()], 0)
    );
}

#[test]
fn a_chat_provider_without_a_background_load_is_read_once_on_the_tick() {
    let (mut hub, reads) = call_with_counting_chat();

    for _ in 0..3 {
        hub.poll_call_chat_history();
        let _ = hub.call_chat_lines();
    }

    let bodies: Vec<String> = hub.call_chat_lines().into_iter().map(|l| l.body).collect();
    assert_eq!(
        (bodies, reads.get()),
        (vec!["from the network".to_string()], 1)
    );
}

#[test]
fn the_first_load_waits_until_the_call_conversation_is_listed() {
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
    hub.attach_chat_provider(Box::new(CountingChat {
        account_id: org.clone(),
        conversations: vec![direct_summary(&org, ADA, ContextKind::Work, 0)],
        reads: Rc::new(Cell::new(0)),
    }));
    hub.set_active_call_conversation(Some(ADA.into()));
    hub.poll_call_chat_history();

    hub.refresh_live_inbox();
    hub.poll_call_chat_history();

    let bodies: Vec<String> = hub.call_chat_lines().into_iter().map(|l| l.body).collect();
    assert_eq!(bodies, vec!["from the network".to_string()]);
}
