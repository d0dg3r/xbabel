//! The meeting's chat as one **MeetingChat** on the reserved Jitsi account, for the length of
//! the **Call** (ticket jitsi-native-call 08).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_core::{CallEvent, ChatLine, ConversationKind};
use xbabel_store::InMemorySecretStore;

const JITSI_URL: &str = "https://meet.jit.si/xbabel-standup";

/// The Jitsi `CallProvider` stand-in: joins, and records what is sent into the meeting's chat.
struct FakeJitsiCall {
    account_id: AccountId,
    state: Option<CallState>,
    sent: Rc<RefCell<Vec<String>>>,
}

impl CallProvider for FakeJitsiCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        self.state
    }
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("place_call"))
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("answer"))
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("reject"))
    }
    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        self.state = Some(CallState::Dialing);
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        Ok(())
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
    fn send_meeting_chat(&mut self, text: &str) -> Result<(), ProviderError> {
        self.sent.borrow_mut().push(text.to_string());
        Ok(())
    }
}

/// A Hub whose Jitsi **Call** joined from the «Standup» **UnifiedEvent** and is connected.
fn connected_jitsi_call(sent: Rc<RefCell<Vec<String>>>) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: Rc::new(RefCell::new(Vec::new())),
            muted: Rc::new(RefCell::new(false)),
            closed: Rc::new(RefCell::new(0)),
        }),
    )
    .expect("boot");
    hub.attach_call_provider(Box::new(FakeJitsiCall {
        account_id: jitsi_hub_account_id(),
        state: None,
        sent,
    }));
    hub.cached_events.push(UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: JITSI_URL.into(),
        }],
        ..UnifiedEvent::default()
    });
    hub.join_event_meeting("standup", 11).expect("Jitsi Call");
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::State(CallState::Connected),
    );
    hub
}

fn jitsi_group_rows(hub: &HubController) -> Vec<(String, bool)> {
    hub.group_list_rows()
        .into_iter()
        .filter(|row| row.account_id == jitsi_hub_account_id())
        .map(|row| (row.title, row.meeting_label.is_some()))
        .collect()
}

#[test]
fn a_live_jitsi_call_lists_one_meeting_chat_under_groups_on_the_reserved_account() {
    let hub = connected_jitsi_call(Rc::default());

    assert_eq!(jitsi_group_rows(&hub), vec![("Standup".to_string(), true)]);
}

#[test]
fn after_hang_up_the_meeting_chat_is_gone_from_groups() {
    let mut hub = connected_jitsi_call(Rc::default());

    hub.hangup_call(&jitsi_hub_account_id()).expect("hang up");

    assert!(jitsi_group_rows(&hub).is_empty());
}

#[test]
fn a_call_the_server_ended_leaves_no_meeting_chat_in_groups() {
    let mut hub = connected_jitsi_call(Rc::default());

    hub.apply_call_event(jitsi_hub_account_id(), CallEvent::State(CallState::Ended));

    assert!(jitsi_group_rows(&hub).is_empty());
}

fn said(who: &str, body: &str) -> CallEvent {
    let mut line = ChatLine::plain(format!("{who}-{body}"), body);
    line.sender_id = Some(who.to_lowercase());
    line.sender_name = Some(who.to_string());
    CallEvent::MeetingChat(line)
}

#[test]
fn the_cockpit_chat_shows_meeting_chat_messages_with_the_senders_name() {
    let mut hub = connected_jitsi_call(Rc::default());

    hub.apply_call_event(jitsi_hub_account_id(), said("Grace", "Hallo zusammen"));

    let lines: Vec<(Option<String>, String)> = hub
        .call_chat_lines()
        .into_iter()
        .map(|line| (line.sender_name, line.body))
        .collect();
    assert_eq!(
        lines,
        vec![(Some("Grace".to_string()), "Hallo zusammen".to_string())]
    );
}

#[test]
fn sending_from_the_cockpit_chat_reaches_the_jitsi_provider() {
    let sent = Rc::new(RefCell::new(Vec::new()));
    let mut hub = connected_jitsi_call(sent.clone());

    hub.send_call_chat_text("Bin gleich da").expect("send");

    assert_eq!(*sent.borrow(), vec!["Bin gleich da".to_string()]);
}

fn meeting_chat_id(hub: &HubController) -> String {
    hub.group_list_rows()
        .into_iter()
        .find(|row| row.account_id == jitsi_hub_account_id())
        .expect("MeetingChat row")
        .conversation_id
}

#[test]
fn opening_the_meeting_chat_under_groups_shows_its_messages_with_sender_names() {
    let mut hub = connected_jitsi_call(Rc::default());
    hub.apply_call_event(jitsi_hub_account_id(), said("Grace", "Agenda?"));
    let id = meeting_chat_id(&hub);

    hub.open_account_conversation(&jitsi_hub_account_id(), &id)
        .expect("open MeetingChat");

    let lines: Vec<(Option<String>, String)> = hub
        .open_thread()
        .expect("open Conversation")
        .lines
        .iter()
        .map(|line| (line.sender_name.clone(), line.body.clone()))
        .collect();
    assert_eq!(
        lines,
        vec![(Some("Grace".to_string()), "Agenda?".to_string())]
    );
}

#[test]
fn the_meeting_chat_writes_no_conversation_to_the_store() {
    let mut hub = connected_jitsi_call(Rc::default());
    hub.apply_call_event(jitsi_hub_account_id(), said("Grace", "Agenda?"));
    let id = meeting_chat_id(&hub);
    hub.open_account_conversation(&jitsi_hub_account_id(), &id)
        .expect("open MeetingChat");
    hub.send_call_chat_text("Gleich").expect("send");
    hub.expand_call_chat();

    hub.hangup_call(&jitsi_hub_account_id()).expect("hang up");

    let stored: Vec<ConversationKind> = hub
        .store
        .list_conversations()
        .expect("stored Conversations")
        .into_iter()
        .filter(|chat| chat.account_id == jitsi_hub_account_id())
        .map(|chat| chat.kind)
        .collect();
    assert!(stored.is_empty());
}

#[test]
fn the_meeting_chat_row_carries_the_jitsi_provider_and_badge() {
    let hub = connected_jitsi_call(Rc::default());

    let row = hub
        .group_list_rows()
        .into_iter()
        .find(|row| row.account_id == jitsi_hub_account_id())
        .expect("MeetingChat row");

    assert_eq!(
        (row.provider, row.account_badge),
        (ProviderKind::Jitsi, "Jitsi".to_string())
    );
}

#[test]
fn the_cockpit_entry_names_the_meeting_chat_of_the_live_call() {
    let hub = connected_jitsi_call(Rc::default());

    let entry = hub.active_call_meeting_chat().expect("cockpit entry");

    assert_eq!(
        (entry.conversation_id, entry.title),
        (meeting_chat_id(&hub), "Standup".to_string())
    );
}

#[test]
fn opening_the_cockpit_entry_shows_the_meeting_chat_under_groups() {
    let mut hub = connected_jitsi_call(Rc::default());
    let id = meeting_chat_id(&hub);

    hub.open_active_call_meeting_chat()
        .expect("open MeetingChat");

    assert_eq!(
        (
            hub.section(),
            hub.open_thread()
                .map(|thread| thread.conversation_id.clone())
        ),
        (HubSection::Groups, Some(id))
    );
}

#[test]
fn the_cockpit_entry_offers_to_open_the_meeting_chat_in_english() {
    let mut hub = connected_jitsi_call(Rc::default());
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("English");

    let entry = hub.active_call_meeting_chat().expect("cockpit entry");

    assert_eq!(entry.open_label, "Open in Groups");
}

#[test]
fn the_meeting_chat_row_names_the_jitsi_account_in_english() {
    let mut hub = connected_jitsi_call(Rc::default());
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("English");

    let badge = hub
        .group_list_rows()
        .into_iter()
        .find(|row| row.account_id == jitsi_hub_account_id())
        .map(|row| row.account_badge);

    assert_eq!(badge, Some("Jitsi".to_string()));
}
