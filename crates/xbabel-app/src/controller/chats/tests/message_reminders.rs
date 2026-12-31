//! Reminders on messages: the times on offer, what the service hears, and the due ones in the
//! reply list of **Today**.

use super::*;
use crate::controller::{MessageActionKind, ReminderChoice};
use chrono::{DateTime, Local, TimeZone};
use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction, MessageActionSupport,
    MessageReminder, ProviderError, ReminderChange, SessionHealth,
};

const ADA: &str = "19:ada_me@unq.gbl.spaces";

/// What the service holds and heard; the test keeps a second handle.
#[derive(Default)]
struct Service {
    listed: RefCell<Vec<MessageReminder>>,
    reads: std::cell::Cell<u32>,
    heard: RefCell<Vec<ChatAction>>,
    refuses: std::cell::Cell<bool>,
}

struct RemindingChat {
    account_id: AccountId,
    keeps_reminders: bool,
    service: Rc<Service>,
    loads: std::cell::Cell<u32>,
    history: RefCell<Option<String>>,
    finished: Vec<FinishedChatAction>,
}

impl ChatProvider for RemindingChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn message_action_support(&self) -> MessageActionSupport {
        MessageActionSupport {
            remind: self.keeps_reminders,
            ..MessageActionSupport::ALL
        }
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(vec![ConversationSummary {
            title: "Ada".into(),
            ..direct_summary(&self.account_id, ADA, ContextKind::Work, 0)
        }])
    }
    fn has_conversation_list(&self) -> bool {
        true
    }
    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(vec![
            ChatLine::plain("1000", "the plan"),
            ChatLine {
                root_id: Some("0900".into()),
                ..ChatLine::plain("1001", "an answer")
            },
        ])
    }
    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        *self.history.borrow_mut() = Some(conversation_id.into());
        true
    }
    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        let id = self.history.borrow_mut().take()?;
        let lines = self.latest_messages(&id);
        Some((id, lines))
    }
    fn begin_background_reminders(&self) -> bool {
        self.service.reads.set(self.service.reads.get() + 1);
        self.loads.set(self.loads.get() + 1);
        true
    }
    fn take_background_reminders(&self) -> Option<Result<Vec<MessageReminder>, ProviderError>> {
        self.loads.set(self.loads.get().checked_sub(1)?);
        Some(Ok(self.service.listed.borrow().clone()))
    }
    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        let ticket = ChatActionTicket::next();
        self.service.heard.borrow_mut().push(action);
        let result = if self.service.refuses.get() {
            Err(ProviderError::new("refused"))
        } else {
            Ok(ChatActionOutcome::Done)
        };
        self.finished.push(FinishedChatAction { ticket, result });
        Some(ticket)
    }
    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut self.finished)
    }
    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// Wednesday, 6 January 2027, 14:20 local time.
fn wednesday() -> DateTime<Local> {
    local(6, 14, 20)
}

fn local(day: u32, hour: u32, minute: u32) -> DateTime<Local> {
    Local
        .with_ymd_and_hms(2027, 1, day, hour, minute, 0)
        .single()
        .expect("local time")
}

fn reminder(message_id: &str, due: DateTime<Local>) -> MessageReminder {
    MessageReminder {
        conversation_id: ADA.into(),
        root_id: message_id.into(),
        message_id: message_id.into(),
        author_name: Some("Ada".into()),
        preview: "the plan".into(),
        due_epoch_secs: due.timestamp(),
    }
}

fn hub_with(keeps_reminders: bool, listed: Vec<MessageReminder>) -> (HubController, Rc<Service>) {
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
    let service = Rc::new(Service::default());
    *service.listed.borrow_mut() = listed;
    hub.attach_chat_provider(Box::new(RemindingChat {
        account_id: org,
        keeps_reminders,
        service: Rc::clone(&service),
        loads: Default::default(),
        history: Default::default(),
        finished: Vec::new(),
    }));
    hub.refresh_live_inbox();
    hub.poll_message_reminders(wednesday().timestamp());
    hub.poll_message_reminders(wednesday().timestamp());
    (hub, service)
}

fn open_ada(hub: &mut HubController) {
    hub.open_conversation(ADA).expect("open");
    hub.settle_open_history();
}

fn labels(hub: &HubController, message_id: &str) -> Vec<String> {
    let actions = hub.open_message_actions(message_id).into_iter();
    actions.map(|action| action.label).collect()
}

fn run(hub: &mut HubController, message_id: &str, kind: MessageActionKind) {
    hub.run_open_message_action(message_id, kind)
        .expect("action");
    hub.poll_chat_actions();
}

fn changes(service: &Service) -> Vec<(String, String, ReminderChange)> {
    let heard = service.heard.borrow();
    heard
        .iter()
        .filter_map(|action| match action {
            ChatAction::ChangeReminder {
                root_id,
                message_id,
                change,
                ..
            } => Some((root_id.clone(), message_id.clone(), *change)),
            _ => None,
        })
        .collect()
}

fn due_ids(hub: &HubController) -> Vec<String> {
    let rows = hub.today_due_reminders().into_iter();
    rows.map(|row| row.message_id).collect()
}

#[test]
fn erinnern_asks_when_with_the_time_of_each_choice() {
    let (mut hub, service) = hub_with(true, Vec::new());
    open_ada(&mut hub);
    assert!(labels(&hub, "1000").contains(&"Erinnern".to_string()));

    run(&mut hub, "1000", MessageActionKind::Remind);

    assert_eq!(
        labels(&hub, "1000"),
        [
            "Später heute (15:30)",
            "Morgen (09:00)",
            "Nächste Woche (Montag 09:00)"
        ]
    );
    assert!(labels(&hub, "1001").contains(&"Erinnern".to_string()));
    assert!(changes(&service).is_empty());
}

#[test]
fn late_in_the_evening_there_is_no_later_today() {
    let (mut hub, _) = hub_with(true, Vec::new());
    open_ada(&mut hub);
    hub.poll_message_reminders(local(6, 23, 10).timestamp());
    run(&mut hub, "1000", MessageActionKind::Remind);
    assert_eq!(
        labels(&hub, "1000"),
        ["Morgen (09:00)", "Nächste Woche (Montag 09:00)"]
    );
}

#[test]
fn each_choice_reaches_the_service_with_its_time() {
    for (choice, at) in [
        (ReminderChoice::LaterToday, local(6, 15, 30)),
        (ReminderChoice::Tomorrow, local(7, 9, 0)),
        (ReminderChoice::NextWeek, local(11, 9, 0)),
    ] {
        let (mut hub, service) = hub_with(true, Vec::new());
        open_ada(&mut hub);
        run(&mut hub, "1000", MessageActionKind::RemindAt(choice));
        let due = ReminderChange::Due {
            due_epoch_secs: at.timestamp(),
        };
        assert_eq!(changes(&service), [("1000".into(), "1000".into(), due)]);
    }
}

#[test]
fn a_channel_answer_names_the_first_post_of_its_exchange() {
    let (mut hub, service) = hub_with(true, Vec::new());
    open_ada(&mut hub);
    run(
        &mut hub,
        "1001",
        MessageActionKind::RemindAt(ReminderChoice::Tomorrow),
    );
    assert_eq!(changes(&service)[0].0, "0900");
}

#[test]
fn a_set_reminder_can_be_changed_and_removed() {
    let (mut hub, service) = hub_with(true, Vec::new());
    open_ada(&mut hub);
    run(
        &mut hub,
        "1000",
        MessageActionKind::RemindAt(ReminderChoice::Tomorrow),
    );
    assert!(labels(&hub, "1000").contains(&"Erinnerung ändern".to_string()));

    run(&mut hub, "1000", MessageActionKind::Remind);
    assert_eq!(
        labels(&hub, "1000").last().map(String::as_str),
        Some("Erinnerung entfernen")
    );
    run(&mut hub, "1000", MessageActionKind::RemoveReminder);

    assert_eq!(changes(&service)[1].2, ReminderChange::Remove);
    assert!(labels(&hub, "1000").contains(&"Erinnern".to_string()));
}

#[test]
fn a_due_reminder_stands_on_today_and_a_later_one_does_not() {
    let (mut hub, _) = hub_with(
        true,
        vec![
            reminder("1000", local(6, 14, 0)),
            reminder("1001", local(6, 15, 30)),
        ],
    );
    assert_eq!(due_ids(&hub), ["1000"]);
    let row = &hub.today_due_reminders()[0];
    assert_eq!(
        (row.title.as_str(), row.preview.as_str()),
        ("Ada", "the plan")
    );

    assert!(!hub.poll_message_reminders(local(6, 15, 29).timestamp()));
    assert!(hub.poll_message_reminders(local(6, 15, 30).timestamp()));
    assert_eq!(due_ids(&hub), ["1000", "1001"]);
}

#[test]
fn a_due_reminder_stays_in_its_context() {
    let (mut hub, _) = hub_with(true, vec![reminder("1000", local(6, 14, 0))]);
    hub.set_context_filter(xbabel_core::ContextFilter::Personal);
    assert!(due_ids(&hub).is_empty());
}

#[test]
fn opening_a_due_reminder_shows_its_message() {
    let (mut hub, _) = hub_with(true, vec![reminder("1000", local(6, 14, 0))]);
    let row = hub.today_due_reminders().remove(0);
    hub.open_due_reminder(&row).expect("open");
    hub.settle_open_history();
    assert!(hub.today_companion_visible());
    assert_eq!(hub.linked_message_to_show().as_deref(), Some("1000"));
    assert_eq!(due_ids(&hub), ["1000"], "only «erledigt» takes it away");
}

#[test]
fn erledigt_completes_the_reminder_at_the_service() {
    let (mut hub, service) = hub_with(true, vec![reminder("1000", local(6, 14, 0))]);
    let row = hub.today_due_reminders().remove(0);
    hub.finish_due_reminder(&row);
    assert!(due_ids(&hub).is_empty(), "gone while the service answers");
    hub.finish_due_reminder(&row);
    hub.poll_chat_actions();
    assert_eq!(
        changes(&service),
        [("1000".into(), "1000".into(), ReminderChange::Done)]
    );
    assert!(due_ids(&hub).is_empty());
}

#[test]
fn a_refused_erledigt_brings_the_row_back() {
    let (mut hub, service) = hub_with(true, vec![reminder("1000", local(6, 14, 0))]);
    service.refuses.set(true);
    let row = hub.today_due_reminders().remove(0);
    hub.finish_due_reminder(&row);
    hub.poll_chat_actions();
    let rows = hub.today_due_reminders();
    assert_eq!((rows.len(), rows[0].refused), (1, true));
}

#[test]
fn a_list_older_than_the_change_does_not_undo_it() {
    let (mut hub, _) = hub_with(true, vec![reminder("1000", local(6, 14, 0))]);
    // A read starts just before «erledigt» and still lists the reminder.
    let start = wednesday().timestamp() + 300;
    hub.poll_message_reminders(start);
    let row = hub.today_due_reminders().remove(0);
    hub.finish_due_reminder(&row);
    hub.poll_chat_actions();
    hub.poll_message_reminders(start + 1);
    assert!(due_ids(&hub).is_empty());
}

#[test]
fn the_reminders_are_read_every_five_minutes() {
    let (mut hub, service) = hub_with(true, Vec::new());
    let start = wednesday().timestamp();
    for second in 1..300 {
        hub.poll_message_reminders(start + second);
    }
    assert_eq!(service.reads.get(), 1);
    hub.poll_message_reminders(start + 300);
    assert_eq!(service.reads.get(), 2);
}

#[test]
fn an_account_without_reminders_offers_none() {
    let (mut hub, service) = hub_with(false, vec![reminder("1000", local(6, 14, 0))]);
    open_ada(&mut hub);
    assert!(!labels(&hub, "1000").contains(&"Erinnern".to_string()));
    assert!(due_ids(&hub).is_empty());
    assert_eq!(service.reads.get(), 0);
}
