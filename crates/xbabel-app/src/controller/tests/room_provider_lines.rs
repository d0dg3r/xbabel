//! Matrix and Talk lines in the open stream of the **Hub**, from recorded server answers.

use super::*;
use crate::controller::stream::PreparedMessage;

#[path = "../../../../xbabel-matrix/tests/support/homeserver.rs"]
mod homeserver;

/// 2026-11-04T10:32:30Z, so 11:32 in Zurich.
const SENT: i64 = 1_793_788_350;

/// The stream of the Group `id` on a German **Hub**, once its history is in.
fn prepared(
    mut hub: HubController,
    provider: Box<dyn ChatProvider + Send>,
    id: &str,
) -> Vec<PreparedMessage> {
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("language");
    hub.attach_blocking_chat_provider(provider);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Groups);
    hub.open_conversation(id).expect("open");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while hub.open_thread().is_none_or(|open| open.lines.is_empty()) {
        assert!(std::time::Instant::now() < deadline, "no history");
        hub.refresh_stream(12);
        hub.poll_open_history();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    hub.set_stream_clock(SENT + 3600, chrono_tz::Europe::Zurich);
    hub.prepared_stream().expect("prepared stream").messages
}

/// Ada, then the signed-in user, then Ben (no display name), a minute apart.
fn matrix_group() -> Vec<PreparedMessage> {
    let base = homeserver::homeserver(
        false,
        vec![
            homeserver::text_event("$1", "@ada:example.test", 1_793_788_350_000, "first"),
            homeserver::text_event("$2", homeserver::OWN_USER, 1_793_788_410_000, "second"),
            homeserver::text_event("$3", "@ben:example.test", 1_793_788_470_000, "third"),
        ],
    );
    let session =
        xbabel_matrix::prepare_restore_session(&base, homeserver::OWN_USER, "DEVICE", "token")
            .expect("session");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_matrix_account(
        "Matrix",
        &base,
        homeserver::OWN_USER,
        "DEVICE",
        "token",
        ContextKind::Personal,
    )
    .expect("matrix account");
    let account_id = hub.config().matrix_accounts[0].account_id.clone();
    let provider = xbabel_matrix::MatrixLiveChatProvider::from_restore(
        account_id,
        ContextKind::Personal,
        session,
    );
    prepared(hub, Box::new(provider), homeserver::ROOM)
}

/// Ada, then the signed-in user, then Ben (no display name), a minute apart.
fn talk_group() -> Vec<PreparedMessage> {
    const ROOMS: &str = r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[{"token":"tok2","name":"Ops","type":2}]}}"#;
    const CHAT: &str = r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[
      {"id":43,"actorType":"users","actorId":"ben","timestamp":1793788470,"message":"third"},
      {"id":42,"actorType":"users","actorId":"joe","actorDisplayName":"Joe Example","timestamp":1793788410,"message":"second"},
      {"id":41,"actorType":"users","actorId":"ada","actorDisplayName":"Ada Example","timestamp":1793788350,"message":"first"}
    ]}}"#;
    let base = homeserver::serve(|path| {
        if path.contains("/cloud/user") {
            r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":{"id":"joe"}}}"#.into()
        } else if path.contains("/chat/") {
            CHAT.into()
        } else {
            ROOMS.into()
        }
    });
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_talk_account("Talk", &base, "joe", "app-password", ContextKind::Work)
        .expect("talk account");
    let account_id = hub.config().talk_accounts[0].account_id.clone();
    let provider = xbabel_talk::TalkHttpChatProvider::new(account_id, base, "joe", "app-password");
    prepared(hub, Box::new(provider), "tok2")
}

#[test]
fn two_senders_in_a_matrix_group_show_two_names_and_two_groups() {
    let messages = matrix_group();

    assert_eq!(messages[0].author_label, "Ada Example");
    assert_eq!(messages[2].author_label, "@ben:example.test");
    assert!(!messages[1].grouped && !messages[2].grouped);
}

#[test]
fn two_senders_in_a_talk_group_show_two_names_and_two_groups() {
    let messages = talk_group();

    assert_eq!(messages[0].author_label, "Ada Example");
    assert_eq!(messages[2].author_label, "ben");
    assert!(!messages[1].grouped && !messages[2].grouped);
}

#[test]
fn an_own_matrix_line_shows_du_on_a_german_hub() {
    assert_eq!(matrix_group()[1].author_label, "Du");
}

#[test]
fn an_own_talk_line_shows_du_on_a_german_hub() {
    assert_eq!(talk_group()[1].author_label, "Du");
}

#[test]
fn a_matrix_line_shows_the_time_the_server_stores() {
    assert_eq!(matrix_group()[0].time_label.as_deref(), Some("11:32"));
}

#[test]
fn a_talk_line_shows_the_time_the_server_stores() {
    assert_eq!(talk_group()[0].time_label.as_deref(), Some("11:32"));
}
