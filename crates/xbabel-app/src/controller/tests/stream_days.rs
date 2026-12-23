//! Day dividers in the open stream of the **Hub**, against the time and zone the shell passes in.

use super::stream_time::open_group;
use super::*;
use crate::controller::stream::PreparedMessage;

/// 2026-11-04T10:32:30Z, 11:32 in Zurich.
const TODAY: i64 = 1_793_788_350;
const DAY: i64 = 24 * 60 * 60;

fn line(id: &str, sent_epoch_secs: Option<i64>) -> ChatLine {
    ChatLine {
        sent_epoch_secs,
        ..ChatLine::plain(id, "hallo").with_sender(Some("Ada"), Some("Ada"))
    }
}

/// The messages of the open stream, seen from Zurich at `now`.
fn messages_at(hub: &mut HubController, now: i64) -> Vec<PreparedMessage> {
    hub.set_stream_clock(now, chrono_tz::Europe::Zurich);
    hub.prepared_stream().expect("prepared stream").messages
}

#[test]
fn a_divider_precedes_the_first_message_of_each_local_day() {
    let mut hub = open_group(vec![
        line("1", Some(TODAY - DAY)),
        line("2", Some(TODAY - DAY + 60)),
        line("3", Some(TODAY)),
    ]);

    let messages = messages_at(&mut hub, TODAY + 3600);

    let divided: Vec<bool> = messages.iter().map(|m| m.divider.is_some()).collect();
    assert_eq!(divided, [true, false, true]);
}

/// The dividers of one message per time in `sent`, seen at `now` in `language`.
fn dividers(language: InterfaceLanguage, sent: &[i64], now: i64) -> Vec<Option<String>> {
    let lines = sent
        .iter()
        .enumerate()
        .map(|(idx, sent)| line(&idx.to_string(), Some(*sent)))
        .collect();
    let mut hub = open_group(lines);
    hub.set_interface_language(language).expect("language");
    messages_at(&mut hub, now)
        .into_iter()
        .map(|message| message.divider)
        .collect()
}

#[test]
fn the_two_newest_days_are_heute_and_gestern() {
    let shown = dividers(InterfaceLanguage::German, &[TODAY - DAY, TODAY], TODAY);

    assert_eq!(shown, [Some("Gestern".into()), Some("Heute".into())]);
}

#[test]
fn the_two_newest_days_are_today_and_yesterday_in_english() {
    let shown = dividers(InterfaceLanguage::English, &[TODAY - DAY, TODAY], TODAY);

    assert_eq!(shown, [Some("Yesterday".into()), Some("Today".into())]);
}

#[test]
fn an_older_day_shows_its_date_in_the_interface_language() {
    let sent = [TODAY - 2 * DAY];

    let german = dividers(InterfaceLanguage::German, &sent, TODAY);
    let english = dividers(InterfaceLanguage::English, &sent, TODAY);

    assert_eq!(german, [Some("2. November".into())]);
    assert_eq!(english, [Some("2 November".into())]);
}

#[test]
fn a_day_of_another_year_shows_its_year() {
    let sent = [TODAY - 365 * DAY];

    let german = dividers(InterfaceLanguage::German, &sent, TODAY);
    let english = dividers(InterfaceLanguage::English, &sent, TODAY);

    assert_eq!(german, [Some("4. November 2025".into())]);
    assert_eq!(english, [Some("4 November 2025".into())]);
}

/// 2026-11-04T23:00:00Z, the midnight that starts 5 November in Zurich.
const MIDNIGHT: i64 = 1_793_833_200;

#[test]
fn messages_around_local_midnight_fall_under_two_dividers_and_two_groups() {
    let mut hub = open_group(vec![
        line("1", Some(MIDNIGHT - 60)),
        line("2", Some(MIDNIGHT + 60)),
    ]);

    let messages = messages_at(&mut hub, MIDNIGHT + 3600);

    assert_eq!(messages[0].divider.as_deref(), Some("Gestern"));
    assert_eq!(messages[1].divider.as_deref(), Some("Heute"));
    assert!(!messages[1].grouped);
}

#[test]
fn after_midnight_the_labels_move_on_in_the_open_conversation() {
    let mut hub = open_group(vec![line("1", Some(MIDNIGHT - 3600))]);
    let before = messages_at(&mut hub, MIDNIGHT - 1);

    let after = messages_at(&mut hub, MIDNIGHT);

    assert_eq!(before[0].divider.as_deref(), Some("Heute"));
    assert_eq!(after[0].divider.as_deref(), Some("Gestern"));
}

#[test]
fn lines_without_a_time_create_no_divider() {
    let mut hub = open_group(vec![
        line("1", None),
        line("2", Some(TODAY)),
        line("3", None),
        line("4", Some(TODAY + 60)),
    ]);

    let messages = messages_at(&mut hub, TODAY + 3600);

    let divided: Vec<bool> = messages.iter().map(|m| m.divider.is_some()).collect();
    assert_eq!(divided, [false, true, false, false]);
}

#[test]
fn a_deleted_first_message_leaves_the_divider_to_the_next_one() {
    let gone = ChatLine {
        deleted: true,
        ..line("1", Some(TODAY))
    };
    let mut hub = open_group(vec![gone, line("2", Some(TODAY + 60))]);

    let messages = messages_at(&mut hub, TODAY + 3600);

    assert_eq!(messages[1].divider.as_deref(), Some("Heute"));
    assert!(!messages[1].grouped);
}

/// A Teams **Conversation** with one older page before the latest one.
struct PagedTeams;

impl ChatProvider for PagedTeams {
    fn account_id(&self) -> &AccountId {
        static ID: std::sync::LazyLock<AccountId> =
            std::sync::LazyLock::new(|| AccountId("teams-org".into()));
        &ID
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: self.account_id().clone(),
            context: ContextKind::Work,
            kind: xbabel_core::ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }])
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(vec![line("3", Some(TODAY))])
    }

    fn older_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(vec![
            line("1", Some(TODAY - DAY)),
            line("2", Some(TODAY - 60)),
        ])
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// Runs the **Hub**'s polls until the open stream holds `count` messages.
fn wait_for_lines(hub: &mut HubController, count: usize) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while hub
        .open_thread()
        .is_none_or(|open| open.lines.len() < count)
    {
        assert!(std::time::Instant::now() < deadline, "no history");
        hub.refresh_stream(12);
        hub.poll_open_history();
        hub.poll_chat_actions();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn loading_older_teams_messages_keeps_one_divider_per_day() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_blocking_chat_provider(Box::new(PagedTeams));
    hub.refresh_live_inbox();
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open");
    wait_for_lines(&mut hub, 1);

    hub.load_older_open_lines().expect("older page");
    wait_for_lines(&mut hub, 3);

    let shown: Vec<Option<String>> = messages_at(&mut hub, TODAY + 3600)
        .into_iter()
        .map(|message| message.divider)
        .collect();
    assert_eq!(shown, [Some("Gestern".into()), Some("Heute".into()), None]);
}

#[test]
fn the_stream_file_paints_the_divider_above_its_message() {
    let shell = include_str!("../../ui_calendar/chat_thread.rs");
    let before_the_row = shell
        .split("for (message_at, item) in prepared.messages.iter().enumerate()")
        .nth(1)
        .expect("message loop")
        .split("let gutter = div()")
        .next()
        .expect("before the row");

    assert!(before_the_row.contains("item.divider"));
    assert!(before_the_row.contains("stream_rows.push("));
}

#[test]
fn a_late_line_of_an_earlier_day_starts_no_second_divider() {
    let shown = dividers(
        InterfaceLanguage::German,
        &[TODAY, TODAY - DAY, TODAY + 60],
        TODAY + 3600,
    );

    assert_eq!(shown, [Some("Heute".into()), None, None]);
}
