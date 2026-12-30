//! Edits, receipts and typing of one row never reach the row of another **Account** that lists
//! the same **Conversation** id (hub-upstream-ui-ports ticket 21).

use super::*;
use crate::controller::chats::{MessageActionKind, StreamBar};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use xbabel_core::{
    AddressBookEntry, ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction,
    MessageActionSupport, ReadReceipt, TypingHint,
};

const ORG: &str = "teams-org";
const PERSONAL: &str = "teams-personal";
const ADA: &str = "19:ada@unq.gbl.spaces";

fn account(id: &str) -> AccountId {
    AccountId(id.into())
}

/// The started actions of both **Account**s, each with its **Account**.
type Started = Rc<RefCell<Vec<(String, ChatAction)>>>;

/// Lists Ada with one own message `m-1`; names itself as the reader of it.
struct Acting {
    account_id: AccountId,
    conversation: ConversationSummary,
    undo_delete: bool,
    started: Started,
    finished: Vec<FinishedChatAction>,
    loading: Cell<bool>,
}

impl ChatProvider for Acting {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(vec![self.conversation.clone()])
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        let mut line = ChatLine::plain("m-1", "mine");
        line.from_self = true;
        Ok(vec![line])
    }

    fn begin_background_latest_messages(&self, _: &str) -> bool {
        self.loading.set(true);
        true
    }

    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        let loaded = self.loading.replace(false);
        loaded.then(|| (ADA.into(), self.latest_messages(ADA)))
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn message_action_support(&self) -> MessageActionSupport {
        MessageActionSupport {
            undo_delete: self.undo_delete,
            ..MessageActionSupport::ALL
        }
    }

    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        let ticket = ChatActionTicket::next();
        if !matches!(action, ChatAction::MarkRead { .. }) {
            let on = self.account_id.0.clone();
            self.started.borrow_mut().push((on, action));
        }
        self.finished.push(FinishedChatAction {
            ticket,
            result: Ok(ChatActionOutcome::Done),
        });
        Some(ticket)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut self.finished)
    }

    fn typing_hints(&self, _: &str) -> Result<Vec<TypingHint>, ProviderError> {
        Ok(Vec::new())
    }

    fn read_receipts(&self, id: &str) -> Result<Vec<ReadReceipt>, ProviderError> {
        Ok(vec![ReadReceipt {
            conversation_or_channel_id: id.into(),
            message_id: "m-1".into(),
            reader_id: self.account_id.0.clone(),
        }])
    }
}

/// Both **Account**s list Ada; her row on `teams-org` is open.
fn hub(undo_delete: bool) -> (HubController, Started) {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    let started = Started::default();
    for (on, context) in [(ORG, ContextKind::Work), (PERSONAL, ContextKind::Personal)] {
        let mut conversation = archive_summary(on, context, ADA, "Ada", ConversationKind::Direct);
        conversation.direct_participant_email = Some(format!("ada@{on}.example"));
        conversation.unread_count = 1;
        hub.attach_chat_provider(Box::new(Acting {
            account_id: account(on),
            conversation,
            undo_delete,
            started: Rc::clone(&started),
            finished: Vec::new(),
            loading: Default::default(),
        }));
    }
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    open(&mut hub, ORG);
    (hub, started)
}

fn open(hub: &mut HubController, on: &str) {
    hub.open_account_conversation(&account(on), ADA)
        .expect("open");
    hub.settle_open_history();
}

fn run(hub: &mut HubController, kind: MessageActionKind) {
    hub.run_open_message_action("m-1", kind).expect("action");
    hub.settle_open_history();
}

fn opened_on(hub: &HubController) -> Option<&str> {
    hub.open_thread()?;
    Some(hub.selected_conversation_account.as_ref()?.0.as_str())
}

#[test]
fn an_edit_of_one_account_is_not_saved_on_the_other() {
    let (mut hub, started) = hub(true);
    run(&mut hub, MessageActionKind::Edit);
    open(&mut hub, PERSONAL);
    assert_eq!(hub.open_composer_bar(), None);
    hub.submit_open_composer(ADA, "hello").expect("send");
    let started = started.borrow();
    assert!(
        matches!(started.as_slice(), [(on, ChatAction::SendText { .. })] if on == PERSONAL),
        "{started:?}"
    );
}

#[test]
fn a_reply_of_one_account_does_not_quote_on_the_other() {
    let (mut hub, started) = hub(true);
    run(&mut hub, MessageActionKind::Reply);
    open(&mut hub, PERSONAL);
    assert_eq!(hub.open_composer_bar(), None);
    hub.submit_open_composer(ADA, "hello").expect("send");
    let started = started.borrow();
    assert!(
        matches!(started.as_slice(), [(on, ChatAction::SendText { .. })] if on == PERSONAL),
        "{started:?}"
    );
}

#[test]
fn a_submitted_edit_leaves_the_composer_with_its_row_and_comes_back_there() {
    let (mut hub, _started) = hub(true);
    hub.run_open_message_action("m-1", MessageActionKind::Edit)
        .expect("edit");
    hub.submit_open_composer(ADA, "hello").expect("save");
    hub.open_account_conversation(&account(PERSONAL), ADA)
        .expect("open");
    assert_eq!(hub.composer_text_after_switch("hello").as_deref(), Some(""));
    hub.open_account_conversation(&account(ORG), ADA)
        .expect("open");
    assert_eq!(hub.composer_text_after_switch("").as_deref(), Some("hello"));
}

#[test]
fn a_delete_question_of_one_account_is_not_answered_on_the_other() {
    let (mut hub, started) = hub(false);
    // Both rows hold their lines already.
    open(&mut hub, PERSONAL);
    open(&mut hub, ORG);
    run(&mut hub, MessageActionKind::Delete);
    open(&mut hub, PERSONAL);
    run(&mut hub, MessageActionKind::Delete);
    assert!(started.borrow().is_empty(), "the second click asks again");
}

#[test]
fn a_delete_is_taken_back_only_on_its_account() {
    let (mut hub, started) = hub(true);
    hub.select_open_message("m-1");
    run(&mut hub, MessageActionKind::Delete);
    open(&mut hub, PERSONAL);
    assert_eq!(hub.open_undo_delete_bar(), None::<StreamBar>);
    hub.undo_open_delete().expect("nothing to undo here");
    assert_eq!(started.borrow().len(), 1, "only the delete");
    open(&mut hub, ORG);
    assert!(hub.open_undo_delete_bar().is_some());
}

#[test]
fn a_selected_message_stays_selected_only_on_its_account() {
    let (mut hub, _started) = hub(true);
    hub.select_open_message("m-1");
    open(&mut hub, PERSONAL);
    assert_eq!(hub.selected_open_message(), None);
}

#[test]
fn read_receipts_load_for_the_row_of_each_account() {
    let (mut hub, _started) = hub(true);
    for on in [ORG, PERSONAL, ORG] {
        open(&mut hub, on);
        hub.poll_open_read_receipts();
        let readers: Vec<String> = hub
            .open_read_receipts(ADA)
            .into_iter()
            .map(|receipt| receipt.reader_id)
            .collect();
        assert_eq!(readers, [on]);
    }
}

#[test]
fn typing_shows_only_in_the_row_of_the_account_it_arrived_on() {
    let (mut hub, _started) = hub(true);
    let hint = TypingHint {
        conversation_or_channel_id: ADA.into(),
        participant_id: "8:ada".into(),
        display_name: "Ada".into(),
    };
    hub.apply_org_typing(&account(ORG), hint, true);
    assert_eq!(hub.open_typing_hints(ADA).expect("hints").len(), 1);
    open(&mut hub, PERSONAL);
    assert_eq!(hub.open_typing_hints(ADA).expect("hints").len(), 0);
}

#[test]
fn a_today_row_opens_on_its_account() {
    let (mut hub, _started) = hub(true);
    hub.close_thread();
    let rows = hub.today_unread_column().rows;
    let row = rows
        .iter()
        .find(|row| row.account_id.0 == PERSONAL)
        .expect("row");
    hub.open_today_unread(&row.account_id, &row.conversation_id)
        .expect("open");
    assert_eq!(opened_on(&hub), Some(PERSONAL));
}

#[test]
fn the_title_of_the_open_row_names_the_participant_of_its_account() {
    let (mut hub, _started) = hub(true);
    open(&mut hub, PERSONAL);
    let peer = hub.open_chat_peer().expect("peer");
    assert_eq!(peer.email.as_deref(), Some("ada@teams-personal.example"));
}

#[test]
fn the_person_card_of_the_open_row_names_the_participant_of_its_account() {
    let (mut hub, _started) = hub(true);
    open(&mut hub, PERSONAL);
    hub.open_person_sheet_for_open_conversation(1_700_000_000);
    let sheet = hub.person_sheet().expect("card");
    assert_eq!(sheet.email.as_deref(), Some("ada@teams-personal.example"));
}

#[test]
fn chat_on_the_person_card_opens_the_account_it_names() {
    let (mut hub, _started) = hub(true);
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@teams-personal.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        }]);
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_000);
    hub.open_person_chat_path(&account(PERSONAL)).expect("chat");
    assert_eq!(opened_on(&hub), Some(PERSONAL));
}

/// A connected **Call** of `teams-personal` with Ada, while her `teams-org` row is open.
fn call_on_personal(hub: &mut HubController) {
    hub.call.active_call_conversation_id = Some(ADA.into());
    hub.call.call_banner = Some(crate::controller::chats::CallBanner {
        account_id: account(PERSONAL),
        state: CallState::Connected,
    });
}

#[test]
fn the_people_list_in_calls_opens_the_account_of_its_path() {
    let (mut hub, _started) = hub(true);
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@teams-personal.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        }]);
    hub.set_calls_people_search_text("Ada");
    let rows = hub.calls_people_rows();
    let (row, path) = rows
        .iter()
        .enumerate()
        .find_map(|(row, entry)| {
            let CallsPeopleRow::Person { paths, .. } = entry else {
                return None;
            };
            let chat = CallsPeoplePath::Chat {
                account_id: account(PERSONAL),
            };
            Some((row, paths.iter().position(|action| action.path == chat)?))
        })
        .expect("chat path");
    hub.choose_calls_people_path(row, path).expect("chat");
    assert_eq!(opened_on(&hub), Some(PERSONAL));
}

#[test]
fn the_presence_of_the_open_row_comes_from_its_account() {
    let (mut hub, _started) = hub(true);
    for chat in &mut hub.cached_conversations {
        chat.presence = Some(if chat.account_id.0 == ORG {
            PresenceStatus::Busy
        } else {
            PresenceStatus::Available
        });
    }
    for (on, shown) in [
        (PERSONAL, PresenceStatus::Available),
        (ORG, PresenceStatus::Busy),
    ] {
        open(&mut hub, on);
        assert_eq!(hub.open_chat_peer().expect("peer").presence, Some(shown));
    }
}

#[test]
fn the_person_card_of_a_call_names_the_participant_of_its_account() {
    let (mut hub, _started) = hub(true);
    call_on_personal(&mut hub);
    hub.open_person_sheet_from_call(1_700_000_000);
    let sheet = hub.person_sheet().expect("card");
    assert_eq!(sheet.email.as_deref(), Some("ada@teams-personal.example"));
}

#[test]
fn the_call_pill_shows_the_title_of_its_account() {
    let (mut hub, _started) = hub(true);
    for chat in &mut hub.cached_conversations {
        chat.title = format!("Ada on {}", chat.account_id.0);
    }
    call_on_personal(&mut hub);
    let now = chrono::DateTime::from_timestamp(1_700_000_000, 0)
        .expect("time")
        .with_timezone(&chrono::Local);
    let Some(TopbarLivePill::ActiveCall { title, .. }) = hub.topbar_live_pill(now) else {
        panic!("a running call has a pill");
    };
    assert_eq!(title, "Ada on teams-personal");
}
