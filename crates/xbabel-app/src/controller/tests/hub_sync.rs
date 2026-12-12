//! One sync fetches the calendar and the mail side by side; the Hub applies each result
//! when it lands (network-off-the-ui-callbacks ticket 01).

use super::*;
use crate::controller::hub_sync::HubSyncStart;
use xbabel_calendar::sync::FetchedCalendar;
use xbabel_core::{AddressBookEntry, MailMessage};
use xbabel_mail::{FakeCardDavDirectory, FakeImapMailbox, FetchedPersonMail};
use xbabel_store::InMemorySecretStore;

const NOW: i64 = 1_800_000_000;

struct SyncingHub {
    hub: HubController,
    calendar_id: String,
}

/// A Hub with an ICS **CalendarSource**, a CardDAV **AddressBookSource** «Kontakte» and an
/// IMAP **MailSource** «Postfach».
fn hub_with_calendar_book_and_inbox() -> SyncingHub {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let calendar_id = hub
        .add_ics_source(
            "Feiertage",
            "http://127.0.0.1:9/feiertage.ics",
            ContextKind::Personal,
            "#2DD4BF",
        )
        .expect("ics");
    hub.add_carddav_address_book(
        "Kontakte",
        "https://carddav.example.com/addressbooks/joe/default/",
        "joe",
        "s3cret",
        ContextKind::Personal,
    )
    .expect("carddav");
    hub.add_imap_mail_source(
        "Postfach",
        "imap.example.com",
        "joe",
        "s3cret",
        ContextKind::Personal,
        Some(993),
    )
    .expect("imap");
    SyncingHub { hub, calendar_id }
}

fn ada_directory() -> FakeCardDavDirectory {
    FakeCardDavDirectory {
        entries: vec![AddressBookEntry {
            source_id: String::new(),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        }],
    }
}

fn ada_mailbox() -> FakeImapMailbox {
    FakeImapMailbox {
        messages: vec![MailMessage {
            id: "imap-ada-1".into(),
            source_id: String::new(),
            context: ContextKind::Personal,
            subject: "Notes".into(),
            snippet: "Engine".into(),
            sent_at_epoch_secs: NOW - 60,
            from: vec!["ada@example.com".into()],
            to: vec!["joe@example.com".into()],
            cc: Vec::new(),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        }],
        bodies: Default::default(),
        calendar_mails: Vec::new(),
    }
}

/// The background mail fetch, run against the fakes with the Hub's own secrets.
fn fetch_mail(hub: &mut HubController, start: &HubSyncStart) -> FetchedPersonMail {
    xbabel_mail::fetch_person_mail(
        &start.address_book_sources,
        &start.mail_sources,
        hub.secrets_mut(),
        start.now_epoch_secs,
        Some(&ada_directory()),
        Some(&ada_mailbox()),
    )
}

fn holiday(syncing: &SyncingHub) -> UnifiedEvent {
    let source = syncing
        .hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.id == syncing.calendar_id)
        .expect("calendar source")
        .clone();
    UnifiedEvent {
        id: "ev-holiday".into(),
        title: "Feiertag".into(),
        start_epoch_secs: NOW + 3_600,
        end_epoch_secs: NOW + 7_200,
        source_accounts: vec![source.account_id],
        source_ids: vec![source.id],
        ..UnifiedEvent::default()
    }
}

fn personen_names(hub: &HubController) -> Vec<String> {
    hub.personen_list()
        .into_iter()
        .map(|row| row.display_name)
        .collect()
}

#[test]
fn the_calendar_result_applies_while_the_mail_fetch_holds() {
    let mut syncing = hub_with_calendar_book_and_inbox();
    let start = syncing.hub.begin_hub_sync(NOW).expect("sync starts");
    let held_mail = fetch_mail(&mut syncing.hub, &start);
    let event = holiday(&syncing);

    syncing
        .hub
        .apply_calendar_sync(
            FetchedCalendar {
                events: vec![event],
                synced_source_ids: vec![syncing.calendar_id.clone()],
                ..FetchedCalendar::default()
            },
            NOW,
        )
        .expect("calendar result");

    let listed: Vec<&str> = syncing
        .hub
        .visible_events()
        .into_iter()
        .map(|event| event.id.as_str())
        .collect();
    assert_eq!(listed, vec!["ev-holiday"]);
    assert!(personen_names(&syncing.hub).is_empty());

    syncing.hub.apply_mail_sync(held_mail, NOW);

    assert_eq!(personen_names(&syncing.hub), vec!["Ada Lovelace"]);
}

#[test]
fn a_second_sync_while_either_half_runs_starts_nothing() {
    let mut syncing = hub_with_calendar_book_and_inbox();
    let start = syncing.hub.begin_hub_sync(NOW).expect("sync starts");
    let held_mail = fetch_mail(&mut syncing.hub, &start);

    assert!(syncing.hub.begin_hub_sync(NOW + 1).is_none());
    syncing.hub.apply_mail_sync(held_mail, NOW);
    assert!(syncing.hub.hub_sync_running());
    assert!(syncing.hub.begin_hub_sync(NOW + 2).is_none());
    syncing
        .hub
        .apply_calendar_sync(
            FetchedCalendar {
                synced_source_ids: vec![syncing.calendar_id.clone()],
                ..FetchedCalendar::default()
            },
            NOW,
        )
        .expect("calendar result");

    assert!(!syncing.hub.hub_sync_running());
    assert!(syncing.hub.begin_hub_sync(NOW + 3).is_some());
}

fn remove_source(hub: &mut HubController, source_id: &str) {
    hub.arm_settings_source_removal(source_id)
        .expect("removal armed");
    hub.commit_settings_source_removal()
        .expect("source removed");
}

fn source_id_named(hub: &HubController, name: &str) -> String {
    let config = hub.config();
    config
        .mail_sources
        .iter()
        .map(|source| (&source.id, &source.name))
        .chain(
            config
                .address_book_sources
                .iter()
                .map(|source| (&source.id, &source.name)),
        )
        .find(|(_, source_name)| source_name.as_str() == name)
        .map(|(id, _)| id.clone())
        .expect("source")
}

#[test]
fn a_mail_source_removed_while_its_fetch_runs_adds_no_mail_message() {
    let mut syncing = hub_with_calendar_book_and_inbox();
    let start = syncing.hub.begin_hub_sync(NOW).expect("sync starts");
    let held_mail = fetch_mail(&mut syncing.hub, &start);
    let inbox = source_id_named(&syncing.hub, "Postfach");
    remove_source(&mut syncing.hub, &inbox);

    syncing.hub.apply_mail_sync(held_mail, NOW);

    syncing
        .hub
        .open_person_sheet_for_participant("Ada Lovelace", Some("ada@example.com"), NOW);
    let sheet = syncing.hub.person_sheet().expect("person sheet");
    assert!(sheet.messages.is_empty(), "{:?}", sheet.messages);
}

#[test]
fn an_address_book_source_switched_off_while_its_fetch_runs_adds_no_person() {
    let mut syncing = hub_with_calendar_book_and_inbox();
    let start = syncing.hub.begin_hub_sync(NOW).expect("sync starts");
    let held_mail = fetch_mail(&mut syncing.hub, &start);
    let book = source_id_named(&syncing.hub, "Kontakte");
    syncing
        .hub
        .toggle_address_book_source(&book, false)
        .expect("switched off");

    syncing.hub.apply_mail_sync(held_mail, NOW);

    assert!(personen_names(&syncing.hub).is_empty());
}

fn failed_inbox(hub: &HubController) -> FetchedPersonMail {
    FetchedPersonMail {
        errors: vec![xbabel_mail::MailSyncError {
            source_id: source_id_named(hub, "Postfach"),
            source_name: "Postfach".into(),
            message: "IMAP login refused".into(),
        }],
        ..FetchedPersonMail::default()
    }
}

#[test]
fn a_failed_mail_source_shows_the_mail_sync_notice() {
    let mut syncing = hub_with_calendar_book_and_inbox();
    syncing.hub.resolve_interface_language("de");
    syncing.hub.begin_hub_sync(NOW).expect("sync starts");
    let failed = failed_inbox(&syncing.hub);

    let notice = syncing.hub.apply_mail_sync(failed, NOW);

    assert_eq!(
        notice.as_deref(),
        Some("Mail-Sync: IMAP login refused (Postfach)")
    );
}

#[test]
fn the_mail_sync_clock_moves_when_the_mail_result_is_applied() {
    let mut syncing = hub_with_calendar_book_and_inbox();
    let start = syncing.hub.begin_hub_sync(NOW).expect("sync starts");
    let held_mail = fetch_mail(&mut syncing.hub, &start);
    syncing
        .hub
        .apply_calendar_sync(
            FetchedCalendar {
                synced_source_ids: vec![syncing.calendar_id.clone()],
                ..FetchedCalendar::default()
            },
            NOW,
        )
        .expect("calendar result");
    assert!(syncing.hub.is_mail_sync_due(NOW + 60));

    syncing.hub.apply_mail_sync(held_mail, NOW);

    assert!(!syncing.hub.is_mail_sync_due(NOW + 60));
}
