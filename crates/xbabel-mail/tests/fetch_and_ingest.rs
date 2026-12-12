//! The mail sync splits into a fetch (no index) and an ingest into the **PersonMailIndex**.

use std::collections::HashSet;

use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookSourceConfig, AddressBookSourceKind, ContextFilter,
    ContextKind, InMemorySecretStore, MailMessage, MailSourceConfig, MailSourceKind, Person,
    PersonMailCache, PersonMailIndex, ProviderError, SecretStore,
};
use xbabel_mail::carddav::{FakeCardDavDirectory, carddav_secret_key};
use xbabel_mail::imap_mail::{FakeImapMailbox, imap_secret_key};
use xbabel_mail::sync::{
    FetchedAddressBook, FetchedMailbox, FetchedPersonMail, MailSyncError, fetch_person_mail,
    ingest_person_mail, live_source_ids,
};

const NOW: i64 = 1_800_000_000;

fn carddav_source(id: &str) -> AddressBookSourceConfig {
    AddressBookSourceConfig {
        id: id.into(),
        account_id: AccountId("carddav-1".into()),
        kind: AddressBookSourceKind::CardDav,
        context: ContextKind::Personal,
        name: "Kontakte".into(),
        enabled: true,
        url: "https://carddav.example.com/addressbooks/joe/default/".into(),
        username: Some("joe@example.com".into()),
    }
}

fn imap_source(id: &str, name: &str) -> MailSourceConfig {
    MailSourceConfig {
        id: id.into(),
        account_id: AccountId("imap-1".into()),
        kind: MailSourceKind::Imap,
        context: ContextKind::Personal,
        name: name.into(),
        enabled: true,
        url: "imap.example.com".into(),
        username: Some("joe@example.com".into()),
        imap_port: Some(993),
        invitation_calendar_id: None,
        invitation_scan: None,
        smtp_host: None,
    }
}

fn ada_entry() -> AddressBookEntry {
    AddressBookEntry {
        source_id: String::new(),
        display_name: "Ada Lovelace".into(),
        emails: vec!["ada@example.com".into()],
        phones: Vec::new(),
        image: None,
        context: ContextKind::Personal,
    }
}

fn mail_from_ada() -> MailMessage {
    MailMessage {
        id: "imap-1".into(),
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
    }
}

#[test]
fn the_fetch_returns_entries_messages_and_errors_without_an_index() {
    let book = carddav_source("ab-carddav");
    let inbox = imap_source("mail-imap", "Postfach");
    let locked = imap_source("mail-locked", "Gesperrt");
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&carddav_secret_key(&book.account_id, &book.id), "s3cret")
        .unwrap();
    secrets
        .set_secret(&imap_secret_key(&inbox.account_id, &inbox.id), "s3cret")
        .unwrap();
    let directory = FakeCardDavDirectory {
        entries: vec![ada_entry()],
    };
    let mailbox = FakeImapMailbox {
        messages: vec![mail_from_ada()],
        bodies: Default::default(),
        calendar_mails: Vec::new(),
    };

    let fetched = fetch_person_mail(
        &[book],
        &[inbox, locked],
        &secrets,
        NOW,
        Some(&directory),
        Some(&mailbox),
    );

    assert_eq!(fetched.address_books.len(), 1);
    assert_eq!(fetched.address_books[0].source_id, "ab-carddav");
    assert_eq!(
        fetched.address_books[0].entries[0].display_name,
        "Ada Lovelace"
    );
    assert_eq!(fetched.mailboxes.len(), 1);
    assert_eq!(fetched.mailboxes[0].source_id, "mail-imap");
    assert_eq!(fetched.mailboxes[0].messages[0].id, "imap-1");
    assert_eq!(fetched.errors.len(), 1);
    assert_eq!(fetched.errors[0].source_id, "mail-locked");
    assert_eq!(fetched.errors[0].source_name, "Gesperrt");
}

struct NoCache;

impl PersonMailCache for NoCache {
    fn upsert_person(&mut self, _person: &Person) -> Result<(), ProviderError> {
        Ok(())
    }

    fn upsert_mail_message(&mut self, _message: &MailMessage) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn grace_entry() -> AddressBookEntry {
    AddressBookEntry {
        display_name: "Grace Hopper".into(),
        emails: vec!["grace@example.com".into()],
        ..ada_entry()
    }
}

#[test]
fn the_ingest_drops_the_results_of_a_source_not_in_the_live_set() {
    let fetched = FetchedPersonMail {
        address_books: vec![
            FetchedAddressBook {
                source_id: "ab-live".into(),
                entries: vec![ada_entry()],
            },
            FetchedAddressBook {
                source_id: "ab-gone".into(),
                entries: vec![grace_entry()],
            },
        ],
        mailboxes: vec![FetchedMailbox {
            source_id: "mail-gone".into(),
            messages: vec![mail_from_ada()],
        }],
        errors: vec![MailSyncError {
            source_id: "mail-gone".into(),
            source_name: "Postfach".into(),
            message: "timeout".into(),
        }],
    };
    let live: HashSet<String> = ["ab-live".to_string()].into_iter().collect();
    let mut index = PersonMailIndex::default();

    let report = ingest_person_mail(fetched, &live, &mut index, &mut NoCache);

    let names: Vec<&str> = index
        .people()
        .iter()
        .map(|person| person.display_name.as_str())
        .collect();
    assert_eq!(names, vec!["Ada Lovelace"]);
    let ada = index.resolve_by_email("ada@example.com").unwrap();
    assert!(
        index
            .history_for(&ada.id, ContextFilter::All, NOW)
            .is_empty()
    );
    assert!(report.errors.is_empty(), "{:?}", report.errors);
}

#[test]
fn the_live_source_ids_are_the_enabled_address_books_and_mailboxes() {
    let book = carddav_source("book-on");
    let book_off = AddressBookSourceConfig {
        enabled: false,
        ..carddav_source("book-off")
    };
    let inbox = imap_source("inbox-on", "Inbox");
    let inbox_off = MailSourceConfig {
        enabled: false,
        ..imap_source("inbox-off", "Archiv")
    };

    let live = live_source_ids(&[book, book_off], &[inbox, inbox_off]);

    let expected: HashSet<String> = ["book-on".to_string(), "inbox-on".to_string()].into();
    assert_eq!(live, expected);
}
