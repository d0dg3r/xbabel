use super::*;

#[test]
fn today_view_stacks_the_interrupt_band_the_agenda_film_and_the_reply_needed_rows() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    assert!(
        today_view.contains("pub(crate) fn render_today"),
        "shell test names the Today view"
    );
    assert!(
        today_view.contains("fn render_today_slot"),
        "shell test names the interrupt slot"
    );
    let render_today = today_view
        .split("pub(crate) fn render_today")
        .nth(1)
        .expect("Today view");
    let slot_at = render_today
        .find("render_today_slot")
        .expect("Today view paints the interrupt slot");
    let agenda_at = render_today
        .find("render_today_agenda")
        .expect("Today view paints the agenda film");
    let reply_at = render_today
        .find("render_today_unread")
        .expect("Today view paints the reply-needed rows");
    assert!(
        slot_at < agenda_at && agenda_at < reply_at,
        "first glance is interrupt, then agenda film, then reply-needed rows"
    );
    assert!(
        !render_today.contains("beside_column"),
        "Today first glance is a companion stack"
    );
}

#[test]
fn today_view_paints_the_local_day_agenda_as_a_film() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    assert!(
        today_view.contains("fn render_today_agenda"),
        "shell test names the agenda film"
    );
    let agenda = today_view
        .split("fn render_today_agenda")
        .nth(1)
        .expect("agenda film")
        .split("fn render_today_header")
        .next()
        .expect("agenda film body");
    assert!(
        agenda.contains("today-agenda-film"),
        "Today paints the local-day agenda as a film"
    );
}

#[test]
fn today_view_shows_the_agenda_inspector_and_keeps_the_reply_needed_rows() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let inspector = include_str!("../../ui_calendar/today.rs");
    assert!(
        today_view.contains("pub(crate) fn render_today"),
        "shell test names the Today view"
    );
    assert!(
        inspector.contains("fn render_today_inspector"),
        "shell test names the agenda inspector"
    );
    let agenda = today_view
        .split("fn render_today_agenda")
        .nth(1)
        .expect("agenda film")
        .split("fn render_today_header")
        .next()
        .expect("agenda film body");
    assert!(agenda.contains("select_event"));
    assert!(agenda.contains("render_today_inspector"));
    let render_today = today_view
        .split("pub(crate) fn render_today")
        .nth(1)
        .expect("Today view");
    assert!(
        render_today.contains("render_today_unread"),
        "reply-needed rows stay on Today while the inspector is open"
    );
}

#[test]
fn today_header_unread_summary_counts_reply_needed_rows() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    hub.cached_conversations.push(ConversationSummary {
        id: "ada".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 2,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.cached_conversations.push(ConversationSummary {
        id: "team".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Team".into(),
        unread_count: 3,
        latest_line: "standup".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    assert_eq!(hub.today_header(now).unread_total, 2);
}

#[test]
fn today_view_fills_the_workspace_width_without_a_measure() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let render_today = today_view
        .split("pub(crate) fn render_today")
        .nth(1)
        .expect("Today view");
    assert!(render_today.contains(".w_full()"));
    assert!(
        !render_today.contains("max_w(") && !render_today.contains("justify_center()"),
        "Today is not a centred column"
    );
}

#[test]
fn today_sections_have_a_quiet_heading_and_no_panel() {
    for (name, source, start, end) in [
        (
            "agenda",
            include_str!("../../ui_calendar/today_slot.rs"),
            "fn render_today_agenda",
            "fn render_today_header",
        ),
        (
            "reply-needed",
            include_str!("../../ui_calendar/today_reply_rows.rs"),
            "fn render_today_unread",
            "fn render_today_reply_row",
        ),
        (
            "Quick Links",
            include_str!("../../ui_calendar/today.rs"),
            "fn render_today_quick_links",
            "fn section_page_header",
        ),
        (
            "News",
            include_str!("../../ui_calendar/today_news.rs"),
            "fn render_today_news",
            "\u{0}",
        ),
    ] {
        let body = source
            .split(start)
            .nth(1)
            .and_then(|rest| rest.split(end).next())
            .expect(name);
        assert!(body.contains("today_kicker("), "{name} has a quiet heading");
        assert!(
            !body.contains("border_color(panel_border)"),
            "{name} has no panel around it"
        );
    }
}

#[test]
fn join_on_the_interrupt_band_sits_under_the_event_title() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let event = today_view
        .split("controller::TodaySlot::Event {")
        .nth(1)
        .and_then(|rest| rest.split("fn render_today_agenda").next())
        .expect("event slot");
    assert!(event.contains("\"today-slot-join\""));
    assert!(
        !event.contains("justify_between()"),
        "Join is not pushed to the far edge"
    );
}

#[test]
fn today_view_paints_a_draft_proposal_as_a_compact_line_below_the_first_glance() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let drafts = include_str!("../../ui_calendar/today.rs");
    assert!(
        today_view.contains("pub(crate) fn render_today"),
        "shell test names the Today view"
    );
    let render_today = today_view
        .split("pub(crate) fn render_today")
        .nth(1)
        .expect("Today view");
    let reply_at = render_today
        .find("render_today_unread")
        .expect("reply-needed rows");
    let draft_at = render_today
        .find("render_today_drafts_preview")
        .expect("DraftProposal line");
    assert!(
        reply_at < draft_at,
        "DraftProposal stays below the first glance"
    );
    assert!(
        drafts.contains("today-draft-line"),
        "Today paints a DraftProposal as a compact line"
    );
}

#[test]
fn empty_agenda_film_stays_and_says_the_day_is_free() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let agenda = today_view
        .split("fn render_today_agenda")
        .nth(1)
        .expect("agenda film")
        .split("fn render_today_header")
        .next()
        .expect("agenda film body");
    assert!(agenda.contains("today-agenda-empty"));
    assert!(agenda.contains("today_day_is_free()"));
}

#[test]
fn today_agenda_film_paints_the_stored_start_and_calendar_source_color() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let agenda = today_view
        .split("fn render_today_agenda")
        .nth(1)
        .expect("agenda film")
        .split("fn render_today_header")
        .next()
        .expect("agenda film body");
    assert!(
        agenda.contains("row.time_label"),
        "film paints the start stored on the UnifiedEvent"
    );
    assert!(
        agenda.contains("row.source_color_hex"),
        "film paints the color stored on the CalendarSource"
    );
}

#[test]
fn today_escape_in_main_clears_the_agenda_inspector_unless_the_palette_is_open() {
    let main = include_str!("../../main.rs");
    let inspector = include_str!("../../ui_calendar/today.rs");
    assert!(
        inspector.contains("fn render_today_inspector"),
        "shell test names the agenda inspector"
    );
    assert!(
        inspector.contains("today-back-to-agenda"),
        "shell test names Zur Agenda"
    );
    assert!(inspector.contains("clear_today_selection()"));
    assert!(
        main.contains("on_today_escape(false)"),
        "shell test names main.rs where Esc is painted"
    );
    assert!(main.contains("on_today_escape(true)"));
}

#[test]
fn today_interrupt_slot_join_stays_on_today() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    assert!(
        today_view.contains("fn render_today_slot"),
        "shell test names the interrupt slot"
    );
    let slot = today_view
        .split("fn render_today_slot")
        .nth(1)
        .expect("interrupt slot")
        .split("fn render_today_agenda")
        .next()
        .expect("interrupt slot body");
    assert!(slot.contains("join_today_slot"));
    assert!(!slot.contains("HubSection::Calendar"));
}

#[test]
fn today_view_does_not_paint_a_jump_to_chats() {
    let unread = include_str!("../../ui_calendar/today.rs");
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    assert!(
        today_view.contains("pub(crate) fn render_today"),
        "shell test names the Today view"
    );
    assert!(
        !unread.contains("today-all-chats"),
        "Alle Chats leaves Today"
    );
    assert!(!unread.contains("today_all_chats()"));
}

#[test]
fn today_agenda_inspector_join_stays_on_today() {
    let inspector = include_str!("../../ui_calendar/today.rs");
    let details = include_str!("../../ui_calendar/inspector.rs");
    let stage = include_str!("../../ui_stage.rs");
    assert!(
        inspector.contains("fn render_today_inspector"),
        "shell test names the agenda inspector"
    );
    assert!(details.contains("insp-join"));
    assert!(details.contains("join_meeting"));
    let join = stage
        .split("fn join_meeting(")
        .nth(1)
        .expect("Join")
        .split("fn toggle_stage_mute")
        .next()
        .expect("Join body");
    assert!(join.contains("join_event_meeting"));
    assert!(!join.contains("HubSection::Calendar"));
}

#[test]
fn person_stays_off_the_today_first_glance() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let render_today = today_view
        .split("pub(crate) fn render_today")
        .nth(1)
        .expect("Today view");
    assert!(
        !render_today.contains("render_people") && !render_today.contains("HubSection::Personen"),
        "Person stays off the Today first glance"
    );
}

#[test]
fn news_items_and_quick_links_stay_on_today_below_the_first_glance() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let render_today = today_view
        .split("pub(crate) fn render_today")
        .nth(1)
        .expect("Today view");
    let reply_at = render_today
        .find("render_today_unread")
        .expect("reply-needed rows");
    let links_at = render_today
        .find("render_today_quick_links")
        .expect("Quick Links");
    let news_at = render_today.find("render_today_news").expect("NewsItems");
    assert!(reply_at < links_at && links_at < news_at);
}

#[test]
fn today_plus_event_opens_the_calendar_editor() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let header = today_view
        .split("fn render_today_header")
        .nth(1)
        .expect("Today header")
        .split("pub(crate) fn render_today")
        .next()
        .expect("Today header body");
    assert!(header.contains("today-header-new-event"));
    assert!(header.contains("open_new_event_editor"));
    assert!(!today_view.contains("fn render_today_event_editor"));
}

#[test]
fn today_split_keeps_the_day_header_interrupt_film_inspector_and_reply_needed_list() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let unread = concat!(
        include_str!("../../ui_calendar/today.rs"),
        include_str!("../../ui_calendar/today_reply_rows.rs")
    );
    let inspector = include_str!("../../ui_calendar/inspector.rs");
    assert!(today_view.contains("today-executive-header"));
    assert!(today_view.contains("today_header("));
    assert!(today_view.contains("fn render_today_slot"));
    assert!(today_view.contains("today-agenda-film"));
    assert!(today_view.contains("today-agenda-empty"));
    assert!(unread.contains("today-inspector"));
    assert!(unread.contains("today-back-to-agenda"));
    assert!(inspector.contains("insp-join"));
    assert!(inspector.contains("inspector_answer"));
    assert!(unread.contains("today_unread_heading()"));
    assert!(unread.contains("today_nothing_unread()"));
    assert!(unread.contains("today-draft-line"));
    assert!(today_view.contains("render_today_quick_links"));
    assert!(today_view.contains("render_today_news"));
}

#[test]
fn today_first_glance_shows_the_live_call_the_agenda_film_and_the_reply_needed_rows() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    hub.cached_events
        .push(timed_event("planung", "Planung", 14, 0));
    hub.cached_conversations.push(ConversationSummary {
        id: "ada".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 1,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.receive_incoming_call(&AccountId("work".into()), 10);

    assert!(matches!(hub.today_slot(now), super::TodaySlot::Call { .. }));
    assert_eq!(
        hub.today_agenda(now)
            .into_iter()
            .map(|row| row.title)
            .collect::<Vec<_>>(),
        vec!["Planung".to_string()]
    );
    assert_eq!(
        hub.today_unread_column()
            .rows
            .into_iter()
            .map(|row| row.title)
            .collect::<Vec<_>>(),
        vec!["Ada".to_string()]
    );
}
