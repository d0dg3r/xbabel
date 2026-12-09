//! The mail sync splits into a fetch (no index) and an ingest into the **PersonMailIndex**.

use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookSourceConfig, AddressBookSourceKind, ContextKind,
    InMemorySecretStore, MailMessage, MailSourceConfig, MailSourceKind, SecretStore,
};
use xbabel_mail::carddav::{FakeCardDavDirectory, carddav_secret_key};
use xbabel_mail::imap_mail::{FakeImapMailbox, imap_secret_key};
use xbabel_mail::sync::fetch_person_mail;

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
