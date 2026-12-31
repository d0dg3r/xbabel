use super::*;
use std::sync::{Arc, Mutex};
use xbabel_core::{DraftProposal, DraftProposalKind};
use xbabel_store::DraftStore;

struct DraftChat {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    sent: Arc<Mutex<Vec<String>>>,
}

impl ChatProvider for DraftChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.conversations.clone())
    }

    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(&mut self, _conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        self.sent.lock().expect("sent").push(text.to_string());
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn work_direct(id: &str, title: &str) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 0,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

fn calendar_update(id: &str) -> DraftProposal {
    DraftProposal {
        id: id.into(),
        kind: DraftProposalKind::CalendarUpdate,
        context_id: ContextKind::Work,
        account_id: AccountId("work".into()),
        conversation_id: None,
        body: "Move dentist".into(),
        event_id: Some("planung".into()),
        title: Some("Dentist".into()),
        start_epoch_secs: Some(1_700_001_000),
        end_epoch_secs: Some(1_700_004_600),
        description: None,
        location: None,
    }
}

fn calendar_create(id: &str) -> DraftProposal {
    DraftProposal {
        id: id.into(),
        kind: DraftProposalKind::CalendarCreate,
        context_id: ContextKind::Work,
        account_id: AccountId("work".into()),
        conversation_id: None,
        body: "Propose dentist".into(),
        event_id: None,
        title: Some("Dentist".into()),
        start_epoch_secs: Some(1_700_001_000),
        end_epoch_secs: Some(1_700_004_600),
        description: Some("Bring x-rays".into()),
        location: Some("Zurich".into()),
    }
}

fn chat_reply(id: &str, conversation_id: &str, body: &str) -> DraftProposal {
    DraftProposal {
        id: id.into(),
        kind: DraftProposalKind::ChatReply,
        context_id: ContextKind::Work,
        account_id: AccountId("work".into()),
        conversation_id: Some(conversation_id.into()),
        body: body.into(),
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    }
}

fn hub_with_today_draft(draft: DraftProposal, conversation: ConversationSummary) -> HubController {
    hub_with_today_draft_sends(draft, conversation).0
}

fn hub_with_today_draft_sends(
    draft: DraftProposal,
    conversation: ConversationSummary,
) -> (HubController, Arc<Mutex<Vec<String>>>) {
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store.create_draft(&draft).expect("create draft");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let sent = Arc::new(Mutex::new(Vec::new()));
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_blocking_chat_provider(Box::new(DraftChat {
        account_id: AccountId("work".into()),
        conversations: vec![conversation],
        sent: Arc::clone(&sent),
    }));
    hub.mark_session_teams_client(&AccountId("work".into()));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Today);
    (hub, sent)
}

#[test]
fn a_draft_proposal_appears_as_a_compact_line_on_today() {
    let hub = hub_with_today_draft(
        chat_reply("draft-today-1", "ada", "On my way"),
        work_direct("ada", "Ada"),
    );

    let preview = hub.today_drafts_preview().expect("today drafts preview");
    assert_eq!(preview.items.len(), 1);
    assert_eq!(preview.items[0].draft_id, "draft-today-1");
    assert_eq!(preview.items[0].summary, "On my way");
}

#[test]
fn opening_a_today_draft_line_keeps_the_section_on_today() {
    let mut hub = hub_with_today_draft(
        chat_reply("draft-today-1", "ada", "On my way"),
        work_direct("ada", "Ada"),
    );

    hub.open_today_draft_line("draft-today-1")
        .expect("open draft line");

    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn opening_a_today_draft_line_opens_that_conversation_stream() {
    let mut hub = hub_with_today_draft(
        chat_reply("draft-today-1", "ada", "On my way"),
        work_direct("ada", "Ada"),
    );

    hub.open_today_draft_line("draft-today-1")
        .expect("open draft line");

    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
}

#[test]
fn opening_a_today_draft_line_keeps_the_today_companion_beside_the_stream() {
    let mut hub = hub_with_today_draft(
        chat_reply("draft-today-1", "ada", "On my way"),
        work_direct("ada", "Ada"),
    );

    hub.open_today_draft_line("draft-today-1")
        .expect("open draft line");

    assert!(hub.today_companion_visible());
}

#[test]
fn opening_a_today_draft_line_prefills_the_composer() {
    let mut hub = hub_with_today_draft(
        chat_reply("draft-today-1", "ada", "On my way"),
        work_direct("ada", "Ada"),
    );

    hub.open_today_draft_line("draft-today-1")
        .expect("open draft line");

    let prefill = hub.take_composer_prefill().expect("composer prefill");
    assert_eq!(prefill.conversation_id.as_deref(), Some("ada"));
    assert_eq!(prefill.body, "On my way");
}

#[test]
fn opening_a_today_draft_line_does_not_send() {
    let (mut hub, sent) = hub_with_today_draft_sends(
        chat_reply("draft-today-1", "ada", "On my way"),
        work_direct("ada", "Ada"),
    );

    hub.open_today_draft_line("draft-today-1")
        .expect("open draft line");

    assert!(sent.lock().expect("sent").is_empty());
}

#[test]
fn opening_a_today_draft_line_leaves_the_draft_for_human_accept() {
    let mut hub = hub_with_today_draft(
        chat_reply("draft-today-1", "ada", "On my way"),
        work_direct("ada", "Ada"),
    );

    hub.open_today_draft_line("draft-today-1")
        .expect("open draft line");

    let left: Vec<String> = hub
        .list_drafts_for_active_context()
        .expect("list drafts")
        .into_iter()
        .map(|draft| draft.id)
        .collect();
    assert_eq!(left, vec!["draft-today-1".to_string()]);
}

#[test]
fn opening_a_today_calendar_draft_line_is_not_a_silent_no_op() {
    let mut hub = hub_with_today_draft(calendar_create("draft-cal-1"), work_direct("ada", "Ada"));

    hub.open_today_draft_line("draft-cal-1")
        .expect("open calendar draft line");
}

#[test]
fn opening_a_today_calendar_draft_line_prefills_the_event_editor() {
    let mut hub = hub_with_today_draft(calendar_create("draft-cal-1"), work_direct("ada", "Ada"));

    hub.open_today_draft_line("draft-cal-1")
        .expect("open calendar draft line");

    let prefill = hub
        .take_event_editor_prefill()
        .expect("event editor prefill");
    assert_eq!(prefill.title, "Dentist");
    assert_eq!(prefill.start_epoch_secs, 1_700_001_000);
    assert_eq!(prefill.end_epoch_secs, 1_700_004_600);
    assert_eq!(prefill.description.as_deref(), Some("Bring x-rays"));
    assert_eq!(prefill.location.as_deref(), Some("Zurich"));
    assert!(prefill.event_id.is_none());
}

#[test]
fn opening_a_today_calendar_draft_line_leaves_the_draft_for_human_accept() {
    let mut hub = hub_with_today_draft(calendar_create("draft-cal-1"), work_direct("ada", "Ada"));

    hub.open_today_draft_line("draft-cal-1")
        .expect("open calendar draft line");

    let left: Vec<String> = hub
        .list_drafts_for_active_context()
        .expect("list drafts")
        .into_iter()
        .map(|draft| draft.id)
        .collect();
    assert_eq!(left, vec!["draft-cal-1".to_string()]);
}

#[test]
fn opening_a_today_calendar_draft_line_does_not_write_the_calendar() {
    let mut hub = hub_with_today_draft(calendar_create("draft-cal-1"), work_direct("ada", "Ada"));
    hub.cached_events.push(UnifiedEvent {
        id: "planung".into(),
        title: "Planung".into(),
        ..UnifiedEvent::default()
    });
    let events_before = hub.visible_events().len();

    hub.open_today_draft_line("draft-cal-1")
        .expect("open calendar draft line");

    assert_eq!(hub.visible_events().len(), events_before);
}

#[test]
fn opening_a_today_calendar_draft_line_opens_the_calendar_editor() {
    let mut hub = hub_with_today_draft(calendar_create("draft-cal-1"), work_direct("ada", "Ada"));

    hub.open_today_draft_line("draft-cal-1")
        .expect("open calendar draft line");

    assert_eq!(hub.section(), HubSection::Calendar);
}

#[test]
fn opening_a_today_calendar_update_draft_line_prefills_the_event_id() {
    let mut hub = hub_with_today_draft(calendar_update("draft-cal-upd"), work_direct("ada", "Ada"));

    hub.open_today_draft_line("draft-cal-upd")
        .expect("open calendar update draft line");

    let prefill = hub
        .take_event_editor_prefill()
        .expect("event editor prefill");
    assert_eq!(prefill.event_id.as_deref(), Some("planung"));
}

#[test]
fn today_view_draft_line_opens_the_stream_composer_prefilled() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let drafts = include_str!("../../ui_calendar/today.rs");
    let stream = include_str!("../../ui_calendar/chat_thread.rs");
    assert!(
        today_view.contains("pub(crate) fn render_today"),
        "shell test names the Today view"
    );
    assert!(
        stream.contains("ComposerTextarea") && stream.contains("chat_draft"),
        "shell test names the stream composer"
    );
    let preview = drafts
        .split("fn render_today_drafts_preview")
        .nth(1)
        .expect("Today draft line")
        .split("fn render_today_quick_links")
        .next()
        .expect("Today draft line body");
    assert!(
        !preview.contains("open_today_drafts"),
        "Today draft line must not jump to the Drafts browse board"
    );
    assert!(
        preview.contains("open_today_draft_line"),
        "Today draft line opens the focused stream through the Hub"
    );
    assert!(
        preview.contains("apply_accepted_draft_prefill")
            || preview.contains("take_composer_prefill"),
        "Today draft line prefills the stream composer"
    );
}

#[test]
fn drafts_browse_board_still_opens_from_overflow_palette_and_shortcut_8() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    hub.open_title_bar_today();
    hub.open_title_bar_overflow_job(HubSection::Drafts);
    assert_eq!(hub.section(), HubSection::Drafts);

    hub.open_title_bar_today();
    let command = hub
        .search_palette("")
        .expect("palette")
        .into_iter()
        .find(|item| {
            matches!(
                item,
                PaletteItem::Command {
                    action: QuickCommand::OpenSection(HubSection::Drafts),
                    ..
                }
            )
        })
        .expect("drafts palette command");
    hub.execute_palette_item(&command, 1_700_000_000)
        .expect("execute drafts");
    assert_eq!(hub.section(), HubSection::Drafts);

    hub.open_title_bar_today();
    assert!(hub.switch_section_by_shortcut("8", false));
    assert_eq!(hub.section(), HubSection::Drafts);
}
