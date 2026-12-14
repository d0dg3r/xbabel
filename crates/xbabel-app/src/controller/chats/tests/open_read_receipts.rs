//! Read receipts of the open **Conversation** read only **Hub** state (call-frame-budget 08).

use super::*;
use std::cell::Cell;
use xbabel_core::{ProviderError, ReadReceipt};

const ADA: &str = "19:ada_me@unq.gbl.spaces";

fn ada_receipt() -> ReadReceipt {
    ReadReceipt {
        conversation_or_channel_id: ADA.into(),
        message_id: "m-1".into(),
        reader_id: "8:orgid:ada".into(),
    }
}

/// A **ChatProvider** that counts every receipt read the **Hub** asks of it.
struct CountingReceipts {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    reads: Rc<Cell<u32>>,
}

impl ChatProvider for CountingReceipts {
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
        Ok(vec![ChatLine::plain("m-1", "hi")])
    }

    fn read_receipts(&self, _: &str) -> Result<Vec<ReadReceipt>, ProviderError> {
        self.reads.set(self.reads.get() + 1);
        Ok(vec![ada_receipt()])
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// A **Hub** with the Teams Org **Conversation** with Ada listed, the provider attached by `attach`.
fn hub_with_org_conversation(attach: impl FnOnce(&mut HubController, AccountId)) -> HubController {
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
    attach(&mut hub, org);
    hub.refresh_live_inbox();
    hub
}

fn counting_receipts(org: &AccountId, reads: &Rc<Cell<u32>>) -> CountingReceipts {
    CountingReceipts {
        account_id: org.clone(),
        conversations: vec![direct_summary(org, ADA, ContextKind::Work, 0)],
        reads: Rc::clone(reads),
    }
}

#[test]
fn rendering_receipts_of_the_open_conversation_asks_the_chat_provider_nothing() {
    let reads = Rc::new(Cell::new(0));
    let mut hub = hub_with_org_conversation(|hub, org| {
        hub.attach_chat_provider(Box::new(counting_receipts(&org, &reads)));
    });
    hub.open_conversation(ADA).expect("open");
    reads.set(0);

    for _ in 0..30 {
        let _ = hub.open_read_receipts(ADA);
    }

    assert_eq!(reads.get(), 0);
}

/// One finished background receipt load, as a **ChatProvider** hands it to the **Hub**.
type FinishedReceipts = (String, Result<Vec<ReadReceipt>, ProviderError>);

/// A **ChatProvider** that loads receipts in the background and counts the starts.
struct BackgroundReceipts {
    counting: CountingReceipts,
    begins: Rc<Cell<u32>>,
    finished: RefCell<Vec<FinishedReceipts>>,
    /// Every started action finishes at once without a server id, as a wrapped send does.
    last_ticket: u64,
    finished_actions: Vec<xbabel_core::FinishedChatAction>,
}

impl ChatProvider for BackgroundReceipts {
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

    fn read_receipts(&self, conversation_id: &str) -> Result<Vec<ReadReceipt>, ProviderError> {
        self.counting.read_receipts(conversation_id)
    }

    fn begin_background_read_receipts(&self, conversation_id: &str) -> bool {
        self.begins.set(self.begins.get() + 1);
        self.finished
            .borrow_mut()
            .push((conversation_id.into(), Ok(vec![ada_receipt()])));
        true
    }

    fn take_background_read_receipts(&self) -> Option<FinishedReceipts> {
        self.finished.borrow_mut().pop()
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn begin_chat_action(
        &mut self,
        _: xbabel_core::ChatAction,
    ) -> Option<xbabel_core::ChatActionTicket> {
        self.last_ticket += 1;
        let ticket = xbabel_core::ChatActionTicket(self.last_ticket);
        self.finished_actions.push(xbabel_core::FinishedChatAction {
            ticket,
            result: Ok(xbabel_core::ChatActionOutcome::Done),
        });
        Some(ticket)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<xbabel_core::FinishedChatAction> {
        std::mem::take(&mut self.finished_actions)
    }
}

/// A **Hub** with Ada's **Conversation** open on a background-loading provider, and its counters.
fn open_on_background_receipts() -> (HubController, Rc<Cell<u32>>, Rc<Cell<u32>>) {
    let reads = Rc::new(Cell::new(0));
    let begins = Rc::new(Cell::new(0));
    let mut hub = hub_with_org_conversation(|hub, org| {
        hub.attach_chat_provider(Box::new(BackgroundReceipts {
            counting: counting_receipts(&org, &reads),
            begins: Rc::clone(&begins),
            finished: RefCell::new(Vec::new()),
            last_ticket: 0,
            finished_actions: Vec::new(),
        }));
    });
    hub.open_conversation(ADA).expect("open");
    (hub, reads, begins)
}

#[test]
fn opening_a_conversation_loads_its_receipts_once_in_the_background() {
    let (mut hub, reads, begins) = open_on_background_receipts();

    let repaints = (0..3).filter(|_| hub.poll_open_read_receipts()).count();

    assert_eq!(
        (
            begins.get(),
            reads.get(),
            repaints,
            hub.open_read_receipts(ADA)
        ),
        (1, 0, 1, vec![ada_receipt()])
    );
}

#[test]
fn a_new_message_in_the_open_conversation_starts_one_new_receipt_load() {
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

    let (mut hub, _reads, begins) = open_on_background_receipts();
    hub.poll_open_read_receipts();
    hub.poll_open_read_receipts();
    hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
        account_id: AccountId("teams-org".into()),
        event: MessageEvent {
            resource_type: "NewMessage".into(),
            kind: EventKind::NewMessage,
            conversation_id: Some(ADA.into()),
            message_id: Some("m-live".into()),
            received_at: chrono::DateTime::from_timestamp(1_765_440_000, 0).expect("time"),
        },
        line: Some(ChatLine::plain("m-live", "seen?")),
    });

    for _ in 0..3 {
        hub.poll_open_read_receipts();
    }

    assert_eq!(begins.get(), 2);
}

#[test]
fn a_send_confirmed_without_a_server_id_starts_one_new_receipt_load() {
    let (mut hub, _reads, begins) = open_on_background_receipts();
    hub.poll_open_read_receipts();
    hub.poll_open_read_receipts();
    hub.send_conversation_text(ADA, "seen?").expect("send");
    hub.poll_chat_actions();

    for _ in 0..3 {
        hub.poll_open_read_receipts();
    }

    assert_eq!(begins.get(), 2);
}
