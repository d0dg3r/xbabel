//! A **Provider** that answers «not started» on the action pair and the background load never
//! gets a blocking call from the **Hub** (network-off-the-chat-mutations 10).

use super::*;
use crate::controller::chats::{HistoryMark, PendingMark};
use xbabel_core::ProviderError;

const ADA: &str = "19:ada_me@unq.gbl.spaces";
const GENERAL: &str = "19:general@thread.tacv2";

type Load = (String, Result<Vec<ChatLine>, ProviderError>);

/// A **ChatProvider** without the action pair, and with the background load only when
/// `loads` holds finished loads; it records every blocking call the **Hub** makes.
struct NotStarted {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    channels: Vec<ChannelSummary>,
    blocking: Rc<RefCell<Vec<&'static str>>>,
    loads: Option<RefCell<Vec<Load>>>,
}

impl NotStarted {
    fn blocked(&self, method: &'static str) -> Result<(), ProviderError> {
        self.blocking.borrow_mut().push(method);
        Ok(())
    }
}

impl ChatProvider for NotStarted {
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

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        Ok(self.channels.clone())
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.blocking.borrow_mut().push("latest_messages");
        Ok(vec![ChatLine::plain("m-1", "hi")])
    }

    fn open_stream(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.blocking.borrow_mut().push("open_stream");
        Ok(vec![ChatLine::plain("m-1", "hi")])
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        self.blocked("send_text")
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        self.blocked("mark_read")
    }

    fn edit_message(&mut self, _: &str, _: &str, _: &str) -> Result<(), ProviderError> {
        self.blocked("edit_message")
    }

    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        let Some(loads) = &self.loads else {
            return false;
        };
        let lines = vec![ChatLine::plain("m-1", "hi")];
        loads.borrow_mut().push((conversation_id.into(), Ok(lines)));
        true
    }

    fn take_background_latest_messages(&self) -> Option<Load> {
        self.loads.as_ref()?.borrow_mut().pop()
    }
}

fn org() -> AccountId {
    AccountId("teams-org".into())
}

/// A **Hub** with a Teams Org **Account** whose **Provider** starts nothing in the background,
/// Ada's **Conversation** and the General **Channel** listed, and the blocking calls it saw.
fn hub_on_not_started() -> (HubController, Rc<RefCell<Vec<&'static str>>>) {
    hub_on(false)
}

/// The same **Hub**; with `loads` its **Provider** loads latest messages in the background.
fn hub_on(loads: bool) -> (HubController, Rc<RefCell<Vec<&'static str>>>) {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.note_live_session(org(), 9222);
    let blocking = Rc::new(RefCell::new(Vec::new()));
    hub.attach_chat_provider(Box::new(NotStarted {
        account_id: org(),
        conversations: vec![direct_summary(&org(), ADA, ContextKind::Work, 0)],
        channels: vec![ChannelSummary {
            id: GENERAL.into(),
            account_id: org(),
            title: "General".into(),
            unread_count: 0,
            latest_line: String::new(),
            team_id: None,
            image: None,
        }],
        blocking: Rc::clone(&blocking),
        loads: loads.then(RefCell::default),
    }));
    hub.refresh_live_inbox();
    (hub, blocking)
}

/// Body and mark of every message the open **Conversation** shows.
fn shown(hub: &HubController) -> Vec<(String, Option<PendingMark>)> {
    hub.prepared_stream()
        .expect("open stream")
        .messages
        .into_iter()
        .map(|message| (message.body, message.pending))
        .collect()
}

#[test]
fn a_send_the_provider_does_not_start_shows_as_not_sent_without_a_blocking_send() {
    let (mut hub, blocking) = hub_on_not_started();
    hub.open_account_conversation(&org(), ADA).expect("open");
    blocking.borrow_mut().clear();

    let _ = hub.send_open_text(ADA, "ping");

    assert_eq!(
        (shown(&hub).pop(), blocking.borrow().contains(&"send_text")),
        (
            Some(("ping".to_string(), Some(PendingMark::NotSent))),
            false
        )
    );
}

#[test]
fn opening_a_conversation_the_provider_does_not_load_shows_could_not_load_without_a_blocking_call()
{
    let (mut hub, blocking) = hub_on_not_started();

    hub.open_account_conversation(&org(), ADA).expect("open");

    assert_eq!(
        (hub.open_history_mark(), blocking.borrow().clone()),
        (Some(HistoryMark::CouldNotLoad), Vec::new())
    );
}

#[test]
fn opening_a_channel_the_provider_does_not_load_shows_could_not_load_without_a_blocking_call() {
    let (mut hub, blocking) = hub_on_not_started();
    hub.set_section(HubSection::Channels);

    hub.open_channel(GENERAL).expect("open");

    assert_eq!(
        (hub.open_history_mark(), blocking.borrow().clone()),
        (Some(HistoryMark::CouldNotLoad), Vec::new())
    );
}

#[test]
fn a_mark_read_the_provider_does_not_start_makes_no_blocking_call() {
    let (mut hub, blocking) = hub_on(true);

    hub.open_account_conversation(&org(), ADA).expect("open");
    hub.poll_open_history();

    assert_eq!(blocking.borrow().clone(), Vec::<&str>::new());
}

#[test]
fn an_edit_the_provider_does_not_start_sets_the_unsupported_notice_without_a_blocking_call() {
    let (mut hub, blocking) = hub_on_not_started();
    hub.open_account_conversation(&org(), ADA).expect("open");

    let _ = hub.edit_open_message(ADA, "m-1", "hello");

    assert_eq!(
        (
            hub.shown_status_error().as_deref(),
            blocking.borrow().clone()
        ),
        (Some("nicht unterstützt: edit_message"), Vec::new())
    );
}
