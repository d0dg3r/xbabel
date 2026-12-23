//! Sent times and groups in the open stream of the **Hub**, in the zone the shell passes in.

use super::*;
use crate::controller::stream::PreparedMessage;

/// 2026-11-04T10:32:30Z, so 11:32 in Zurich.
const SENT: i64 = 1_793_788_350;

const STREAM_SHELL: &str = include_str!("../../ui_calendar/chat_thread.rs");

fn line(id: &str, sender: &str, sent_epoch_secs: Option<i64>) -> ChatLine {
    ChatLine {
        sent_epoch_secs,
        ..ChatLine::plain(id, "hallo").with_sender(Some(sender), Some(sender))
    }
}

/// The messages of a Group whose **Provider** stores `lines`, seen from Zurich.
fn prepared(lines: Vec<ChatLine>) -> Vec<PreparedMessage> {
    prepared_in(lines, chrono_tz::Europe::Zurich)
}

fn prepared_in(lines: Vec<ChatLine>, zone: chrono_tz::Tz) -> Vec<PreparedMessage> {
    let mut hub = open_group(lines);
    hub.set_stream_clock(SENT + 3600, zone);
    hub.prepared_stream().expect("prepared stream").messages
}

/// A Hub with that Group open and its history landed.
pub(super) fn open_group(lines: Vec<ChatLine>) -> HubController {
    let (mut hub, account_id) = boot_slack_hub(ContextKind::Work);
    hub.attach_blocking_chat_provider(Box::new(FakeChat {
        account_id: account_id.clone(),
        health: SessionHealth::Connected,
        conversations: Ok(vec![ConversationSummary {
            id: "G1".into(),
            account_id,
            context: ContextKind::Work,
            kind: xbabel_core::ConversationKind::Group,
            title: "Ops".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }]),
        messages: Ok(lines),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Groups);
    hub.open_conversation("G1").expect("open");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while hub.open_thread().is_none_or(|open| open.lines.is_empty()) {
        assert!(std::time::Instant::now() < deadline, "no history");
        hub.refresh_stream(12);
        hub.poll_open_history();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    hub
}

#[test]
fn the_first_message_of_a_group_shows_its_time_in_the_local_zone() {
    let messages = prepared(vec![line("1", "Ada", Some(SENT))]);

    assert_eq!(messages[0].time_label.as_deref(), Some("11:32"));
}

#[test]
fn a_message_more_than_five_minutes_later_starts_a_new_group() {
    let messages = prepared(vec![
        line("1", "Ada", Some(SENT)),
        line("2", "Ada", Some(SENT + 301)),
    ]);

    assert!(!messages[1].grouped);
}

#[test]
fn a_message_exactly_five_minutes_later_stays_in_the_group() {
    let messages = prepared(vec![
        line("1", "Ada", Some(SENT)),
        line("2", "Ada", Some(SENT + 300)),
    ]);

    assert!(messages[1].grouped);
}

#[test]
fn another_sender_starts_a_new_group_within_five_minutes() {
    let messages = prepared(vec![
        line("1", "Ada", Some(SENT)),
        line("2", "Ben", Some(SENT + 10)),
    ]);

    assert!(!messages[1].grouped);
}

#[test]
fn a_grouped_message_keeps_its_own_time_for_the_hover() {
    let messages = prepared(vec![
        line("1", "Ada", Some(SENT)),
        line("2", "Ada", Some(SENT + 120)),
    ]);

    assert_eq!(messages[1].time_label.as_deref(), Some("11:34"));
}

#[test]
fn a_line_without_a_time_shows_none() {
    let messages = prepared(vec![line("1", "Ada", None)]);

    assert_eq!(messages[0].time_label, None);
}

#[test]
fn lines_without_a_time_group_by_sender() {
    let messages = prepared(vec![
        line("1", "Ada", Some(SENT)),
        line("2", "Ada", None),
        line("3", "Ben", None),
    ]);

    assert!(messages[1].grouped);
    assert!(!messages[2].grouped);
}

#[test]
fn the_stream_file_paints_the_time_beside_the_sender() {
    let header = STREAM_SHELL
        .split(".child(item.author_label.clone())")
        .nth(1)
        .expect("sender header")
        .split("if !body_text.is_empty()")
        .next()
        .expect("header body");

    assert!(header.contains("item.time_label"));
}

#[test]
fn the_stream_file_reveals_the_time_of_a_grouped_message_on_hover() {
    let gutter = STREAM_SHELL
        .split("let gutter = div()")
        .nth(1)
        .expect("gutter")
        .split("let mut body_col")
        .next()
        .expect("gutter body");

    assert!(gutter.contains("item.time_label"));
    assert!(gutter.contains(".invisible()"));
    assert!(gutter.contains(".group_hover(row_group.clone()"));
    assert!(STREAM_SHELL.contains(".group(row_group)"));
}

#[test]
fn the_time_is_read_in_the_zone_the_shell_passes() {
    let messages = prepared_in(vec![line("1", "Ada", Some(SENT))], chrono_tz::Asia::Tokyo);

    assert_eq!(messages[0].time_label.as_deref(), Some("19:32"));
}

#[test]
fn the_stream_file_passes_the_current_time_and_zone_to_the_hub() {
    let paint = STREAM_SHELL
        .split("let stage_pane")
        .next()
        .expect("before the stage");

    assert!(paint.contains(".set_stream_clock(chrono::Utc::"));
    assert!(paint.contains("timestamp(), self.hub.hub_tz())"));
}

#[test]
fn a_deleted_line_does_not_join_the_next_one_to_another_sender() {
    let messages = prepared(vec![
        line("1", "Bob", Some(SENT)),
        ChatLine {
            deleted: true,
            ..line("2", "Ada", Some(SENT + 60))
        },
        line("3", "Ada", Some(SENT + 120)),
    ]);

    assert!(!messages[2].grouped);
}

#[test]
fn the_pause_is_measured_from_the_previous_visible_line() {
    let messages = prepared(vec![
        line("1", "Ada", Some(SENT)),
        ChatLine {
            deleted: true,
            ..line("2", "Ada", Some(SENT + 240))
        },
        line("3", "Ada", Some(SENT + 480)),
    ]);

    assert!(!messages[2].grouped);
}
