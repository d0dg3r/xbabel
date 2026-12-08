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
