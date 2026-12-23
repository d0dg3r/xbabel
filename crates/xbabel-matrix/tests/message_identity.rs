//! Who wrote a Matrix line and when, from recorded homeserver answers.

#[path = "support/homeserver.rs"]
mod homeserver;

use homeserver::{ROOM, homeserver, text_event};
use xbabel_core::{AccountId, ChatLine, ChatProvider, ContextKind};
use xbabel_matrix::{MATRIX_ELEMENT_FALLBACK, MatrixLiveChatProvider, prepare_restore_session};

fn provider(base: &str) -> MatrixLiveChatProvider {
    let session =
        prepare_restore_session(base, homeserver::OWN_USER, "DEVICE", "token").expect("session");
    MatrixLiveChatProvider::from_restore(
        AccountId("matrix-1".into()),
        ContextKind::Personal,
        session,
    )
}

/// The history of one **Conversation**, oldest first.
fn history() -> Vec<ChatLine> {
    let base = homeserver(
        false,
        vec![
            text_event("$1", "@ada:example.test", 1_793_788_350_000, "first"),
            text_event("$2", homeserver::OWN_USER, 1_793_788_410_000, "second"),
            text_event("$3", "@ben:example.test", 1_793_788_470_999, "third"),
        ],
    );
    provider(&base).latest_messages(ROOM).expect("history")
}

#[test]
fn a_matrix_line_carries_the_sender_id_and_display_name() {
    let lines = history();

    assert_eq!(lines[0].sender_id.as_deref(), Some("@ada:example.test"));
    assert_eq!(lines[0].sender_name.as_deref(), Some("Ada Example"));
}

#[test]
fn a_matrix_sender_without_a_display_name_is_named_by_id() {
    assert_eq!(
        history()[2].sender_name.as_deref(),
        Some("@ben:example.test")
    );
}

#[test]
fn only_the_signed_in_users_matrix_line_is_marked_own() {
    let own: Vec<bool> = history().iter().map(|line| line.from_self).collect();

    assert_eq!(own, [false, true, false]);
}

#[test]
fn a_matrix_line_carries_the_origin_server_time_in_seconds() {
    assert_eq!(history()[2].sent_epoch_secs, Some(1_793_788_470));
}

#[test]
fn an_encrypted_room_without_readable_lines_still_answers_with_the_element_fallback() {
    let base = homeserver(true, Vec::new());

    let err = provider(&base)
        .latest_messages(ROOM)
        .expect_err("nothing readable");

    assert_eq!(err.message, MATRIX_ELEMENT_FALLBACK);
}
