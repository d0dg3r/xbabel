//! The Graph access token read of the 15-second round runs off the tick (ticket 01).

use super::teams_session_page::{RunningOrgSession, running_org_session, wait_until};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use xbabel_core::outlook_graph_secret_key;

#[test]
fn the_graph_token_round_returns_while_the_page_reader_holds() {
    let mut session = running_org_session();

    let started = Instant::now();
    session.hub.poll_teams_sessions();

    assert!(started.elapsed() < Duration::from_secs(1));
    wait_until(|| session.reader.reads() == 1);
    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored, None);
}

#[test]
fn a_finished_graph_token_is_in_the_keyring_after_the_next_tick() {
    let mut session = running_org_session();
    session.reader.answer(Some("graph-token-a"));

    session.hub.poll_teams_sessions();
    wait_until(|| {
        !session
            .hub
            .teams_runtime()
            .graph_token_read_pending(&session.account_id)
    });
    session.hub.take_teams_graph_tokens();

    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored.as_deref(), Some("graph-token-a"));
}

fn finish_round(session: &mut RunningOrgSession, token: Option<&str>) {
    session.reader.answer(token);
    session.hub.poll_teams_sessions();
    wait_until(|| {
        !session
            .hub
            .teams_runtime()
            .graph_token_read_pending(&session.account_id)
    });
    session.hub.take_teams_graph_tokens();
}

#[test]
fn two_rounds_reading_the_same_graph_token_write_the_keyring_once() {
    let mut session = running_org_session();

    finish_round(&mut session, Some("graph-token-a"));
    finish_round(&mut session, Some("graph-token-a"));

    assert_eq!(session.reader.reads(), 2);
    assert_eq!(session.keyring_writes.load(Ordering::SeqCst), 1);
}

#[test]
fn a_round_whose_reader_finds_no_graph_token_deletes_the_keyring_entry() {
    let mut session = running_org_session();
    finish_round(&mut session, Some("graph-token-a"));

    finish_round(&mut session, None);

    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored, None);
}

#[test]
fn a_backup_import_that_restores_an_older_graph_token_is_overwritten_by_the_next_round() {
    let mut session = running_org_session();
    finish_round(&mut session, Some("graph-token-a"));
    session
        .hub
        .create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("backup");
    finish_round(&mut session, Some("graph-token-b"));
    session
        .hub
        .begin_hub_backup_import_from_list("Koffer", "correct horse")
        .expect("unseal");
    session.hub.confirm_hub_backup_import().expect("import");
    session.hub.finish_teams_session_starts();

    finish_round(&mut session, Some("graph-token-b"));

    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored.as_deref(), Some("graph-token-b"));
}

#[test]
fn a_graph_token_read_that_finishes_after_the_account_is_removed_stays_out_of_the_keyring() {
    let mut session = running_org_session();
    session.hub.poll_teams_sessions();
    wait_until(|| session.reader.reads() == 1);
    session
        .hub
        .arm_settings_account_removal(&session.account_id)
        .expect("armed");
    session
        .hub
        .commit_settings_account_removal()
        .expect("removed");

    session.reader.answer(Some("graph-token-late"));
    std::thread::sleep(Duration::from_millis(100));
    session.hub.take_teams_graph_tokens();

    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored, None);
}

fn files_under(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).expect("read dir").flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

#[test]
fn the_graph_token_round_writes_the_token_to_no_file() {
    let mut session = running_org_session();

    finish_round(&mut session, Some("graph-token-zero-file"));

    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored.as_deref(), Some("graph-token-zero-file"));
    let files = files_under(session.root.path());
    assert!(!files.is_empty());
    for file in files {
        let bytes = std::fs::read(&file).expect("read file");
        let needle = b"graph-token-zero-file";
        assert!(
            !bytes.windows(needle.len()).any(|window| window == needle),
            "token written to {}",
            file.display()
        );
    }
}

#[test]
fn the_shell_leaves_the_graph_token_to_the_hub() {
    let ui_stage = include_str!("../../ui_stage.rs");
    let hub_tick = include_str!("../../hub_tick.rs");

    assert!(ui_stage.contains("self.hub.poll_teams_sessions()"));
    assert!(!ui_stage.contains("install_runtime_graph_token"));
    assert!(!ui_stage.contains("read_graph_token"));
    assert!(hub_tick.contains("self.hub.take_teams_graph_tokens()"));
}
