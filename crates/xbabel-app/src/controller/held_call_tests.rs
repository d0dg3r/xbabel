use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use xbabel_core::{ContextKind, IncomingCallOffer, InterfaceLanguage};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

const CHRIS: &str = "19:chris_me@unq.gbl.spaces";
const ANA: &str = "19:ana_me@unq.gbl.spaces";
const TEAM: &str = "19:team@thread.v2";

struct Desk {
    hub: HubController,
    org: AccountId,
    log: Rc<RefCell<Vec<String>>>,
}

fn chat(org: &AccountId, id: &str, title: &str, kind: ConversationKind) -> ConversationSummary {
    let direct = kind == ConversationKind::Direct;
    ConversationSummary {
        id: id.into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind,
        title: title.into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: direct.then(|| format!("8:orgid:{}", title.to_lowercase())),
    }
}

impl Desk {
    /// In a 1:1 **Call** with Chris.
    fn new() -> Self {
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
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("language");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![
                chat(&org, CHRIS, "Chris", ConversationKind::Direct),
                chat(&org, ANA, "Ana", ConversationKind::Direct),
                chat(&org, TEAM, "Team", ConversationKind::Group),
            ],
        ));
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        hub.refresh_live_inbox();
        hub.place_call(CHRIS).expect("call");
        log.borrow_mut().clear();
        Self { hub, org, log }
    }

    fn hold(&mut self) {
        self.tell(CallEvent::Hold(CallHoldState::Local));
    }

    /// Chris on **Hold** aside, the **Call** of `conversation` answered.
    fn with_second_call(conversation: &str) -> Self {
        let mut desk = Self::new();
        desk.hold();
        desk.ring(conversation);
        desk.hub.answer_call(&desk.org.clone()).expect("answer");
        desk
    }

    fn ring(&mut self, conversation: &str) {
        let offer = IncomingCallOffer {
            ring_id: 2,
            caller: Participant {
                id: "8:orgid:ana".into(),
                display_name: "Ana".into(),
                email: None,
            },
            conversation_id: Some(conversation.into()),
            video: false,
            is_group: conversation == TEAM,
            subject: None,
        };
        self.hub.receive_incoming_call_offer(&self.org, offer, 10);
    }

    fn tell(&mut self, event: CallEvent) {
        self.hub.apply_call_event(self.org.clone(), event);
    }

    /// The commands sent since the last look, without the saved devices each **Call** gets.
    fn sent(&self) -> Vec<String> {
        const DEVICES: [&str; 4] = ["refresh_devices", "list_cameras", "select_", "set_mic_"];
        let mut sent = std::mem::take(&mut *self.log.borrow_mut());
        sent.retain(|command| !DEVICES.iter().any(|device| command.starts_with(device)));
        sent
    }

    fn view(&self) -> HeldCallView {
        self.hub.held_call_view().expect("a held call")
    }

    fn finished_calls(&self) -> Vec<String> {
        let rows = self.hub.call_history();
        rows.iter().map(|row| row.counterpart.clone()).collect()
    }
}

#[test]
fn answering_while_a_call_is_on_hold_keeps_it_and_ending_the_second_brings_it_back() {
    let mut desk = Desk::with_second_call(ANA);
    assert_eq!(desk.sent(), ["keep-held", "answer"]);
    assert_eq!(desk.view().title, "On hold: Chris");
    assert_eq!(desk.hub.active_call_conversation_id(), Some(ANA));
    // The second Call is not on Hold.
    let hold = desk.hub.call_hold_view().expect("hold");
    assert_eq!(hold.button_label, "Hold");

    desk.hub.hangup_call(&desk.org.clone()).expect("hangup");
    assert_eq!(desk.sent(), ["hangup", "take-back-held"]);
    assert_eq!(desk.hub.held_call_view(), None);
    assert_eq!(desk.hub.active_call_conversation_id(), Some(CHRIS));
    let hold = desk.hub.call_hold_view().expect("hold");
    assert_eq!(hold.button_label, "Resume");
    assert_eq!(desk.finished_calls(), ["Ana"]);
}

#[test]
fn a_call_that_is_not_on_hold_still_ends_when_another_is_answered() {
    let mut desk = Desk::new();
    assert!(!desk.hub.conversation_place_ready(ANA));
    desk.ring(ANA);
    desk.hub.answer_call(&desk.org.clone()).expect("answer");
    assert_eq!(desk.sent(), ["hangup", "answer"]);
    assert_eq!(desk.hub.held_call_view(), None);
}

#[test]
fn a_second_call_can_be_placed_while_the_first_is_on_hold_but_no_third() {
    let mut desk = Desk::new();
    desk.hold();
    desk.hub.place_call(ANA).expect("second call");
    assert_eq!(desk.sent()[0], "keep-held");
    assert_eq!(desk.view().title, "On hold: Chris");
    desk.hold();
    assert!(!desk.hub.conversation_place_ready(TEAM));
}

#[test]
fn merging_takes_the_held_person_over_and_the_held_call_is_gone() {
    let mut desk = Desk::with_second_call(ANA);
    assert_eq!(desk.view().merge_label, Some("Merge calls"));
    desk.sent();
    desk.hub.merge_held_call().expect("merge");
    assert_eq!(desk.sent(), ["merge-held:8:orgid:chris:8:orgid:ana"]);
    let view = desk.view();
    assert_eq!((view.merge_label, view.status), (None, Some("Merging …")));
    desk.hub.merge_held_call().expect("a second click");
    assert!(desk.sent().is_empty());

    desk.tell(CallEvent::HeldCallMerged {
        conversation_id: Some("19:three@thread.v2".into()),
    });
    assert_eq!(desk.hub.held_call_view(), None);
    assert_eq!(
        desk.hub.active_call_conversation_id(),
        Some("19:three@thread.v2")
    );
    assert_eq!(desk.finished_calls(), ["Chris"]);
    desk.hub.hangup_call(&desk.org.clone()).expect("hangup");
    assert_eq!(desk.sent(), ["hangup"]);
}

#[test]
fn a_live_group_takes_the_held_person_in_without_a_new_chat() {
    let mut desk = Desk::with_second_call(TEAM);
    desk.sent();
    desk.hub.merge_held_call().expect("merge");
    assert_eq!(desk.sent(), ["merge-held:8:orgid:chris:-"]);
    desk.tell(CallEvent::HeldCallMerged {
        conversation_id: None,
    });
    assert_eq!(desk.hub.active_call_conversation_id(), Some(TEAM));
}

#[test]
fn a_refused_merge_keeps_both_calls_and_can_be_tried_again() {
    let mut desk = Desk::with_second_call(ANA);
    desk.hub.merge_held_call().expect("merge");
    desk.tell(CallEvent::MergeFailed);
    let view = desk.view();
    assert_eq!(
        view.status,
        Some("The calls could not be merged. Both go on.")
    );
    assert_eq!(view.merge_label, Some("Merge calls"));
    assert_eq!(desk.hub.active_call_conversation_id(), Some(ANA));
    assert!(desk.finished_calls().is_empty());
}

#[test]
fn a_held_call_the_other_side_ends_leaves_the_live_one_alone() {
    let mut desk = Desk::with_second_call(ANA);
    desk.tell(CallEvent::HeldCallEnded);
    assert_eq!(desk.hub.held_call_view(), None);
    assert_eq!(desk.hub.active_call_conversation_id(), Some(ANA));
    assert_eq!(desk.finished_calls(), ["Chris"]);
}
