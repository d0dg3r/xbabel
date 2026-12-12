use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use serde_json::json;
use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookSourceConfig, AddressBookSourceKind, ContextFilter,
    ContextKind, InMemorySecretStore, MAIL_HISTORY_WINDOW_SECS, MailMessage, MailSourceConfig,
    MailSourceKind, Person, PersonMailCache, PersonMailIndex, ProviderError, SecretStore,
};
use xbabel_mail::carddav::{FakeCardDavDirectory, carddav_secret_key};
use xbabel_mail::google::gmail_secret_key;
use xbabel_mail::graph::graph_mail_secret_key;
use xbabel_mail::imap_mail::{FakeImapMailbox, imap_secret_key};
use xbabel_mail::sync::{
    sync_address_book_sources, sync_carddav_with_fake, sync_imap_with_fake, sync_mail_sources,
};

struct MemoryPersonMailCache {
    people: Vec<Person>,
    messages: Vec<MailMessage>,
}

impl PersonMailCache for MemoryPersonMailCache {
    fn upsert_person(&mut self, person: &Person) -> Result<(), ProviderError> {
        if let Some(existing) = self.people.iter_mut().find(|p| p.id == person.id) {
            *existing = person.clone();
        } else {
            self.people.push(person.clone());
        }
        Ok(())
    }

    fn upsert_mail_message(&mut self, message: &MailMessage) -> Result<(), ProviderError> {
        if let Some(existing) = self.messages.iter_mut().find(|m| m.id == message.id) {
            *existing = message.clone();
        } else {
            self.messages.push(message.clone());
        }
        Ok(())
    }
}

fn serve_json(body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 8192];
        let _ = stream.read(&mut buf);
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    });
    format!("http://{addr}")
}

#[test]
fn graph_contacts_and_mail_sync_into_person_index() {
    let contacts_body = json!({
        "value": [{
            "displayName": "Ada Lovelace",
            "emailAddresses": [{ "address": "ada@example.com" }]
        }]
    })
    .to_string();
    let contacts_base = serve_json(contacts_body);

    let mail_body = json!({
        "value": [{
            "id": "m1",
            "subject": "Hello",
            "bodyPreview": "Hi Ada",
            "receivedDateTime": "2024-01-15T12:00:00Z",
            "from": { "emailAddress": { "address": "ada@example.com" } },
            "toRecipients": [{ "emailAddress": { "address": "me@example.com" } }],
            "ccRecipients": []
        }]
    })
    .to_string();
    let mail_base = serve_json(mail_body);

    let account = AccountId("work".into());
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&graph_mail_secret_key(&account), "tok")
        .unwrap();

    let ab = AddressBookSourceConfig {
        id: "ab-graph".into(),
        account_id: account.clone(),
        kind: AddressBookSourceKind::GraphContacts,
        context: ContextKind::Work,
        name: "Graph".into(),
        enabled: true,
        url: contacts_base,
        username: None,
    };
    let mail = MailSourceConfig {
        id: "mail-graph".into(),
        account_id: account,
        kind: MailSourceKind::GraphMail,
        context: ContextKind::Work,
        name: "Graph Mail".into(),
        enabled: true,
        url: mail_base,
        username: None,
        imap_port: None,
        invitation_calendar_id: None,
        invitation_scan: None,
        smtp_host: None,
    };

    let mut index = PersonMailIndex::default();
    let mut cache = MemoryPersonMailCache {
        people: Vec::new(),
        messages: Vec::new(),
    };

    let ab_report = sync_address_book_sources(&[ab], &secrets, &mut index, &mut cache, None);
    assert_eq!(ab_report.errors, vec![]);
    assert_eq!(ab_report.synced_address_books, 1);
    assert_eq!(index.people().len(), 1);

    let now = 1_705_320_000; // ~2024-01-15
    let mail_report = sync_mail_sources(&[mail], &secrets, &mut index, &mut cache, now, None);
    assert_eq!(mail_report.errors, vec![]);
    assert_eq!(mail_report.synced_mailboxes, 1);

    let person_id = &index.people()[0].id;
    let history = index.history_for(person_id, ContextFilter::All, now);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, "m1");
    assert_eq!(cache.messages.len(), 1);
}

#[test]
fn google_people_and_gmail_sync_into_person_index() {
    let people_body = json!({
        "connections": [{
            "names": [{ "displayName": "Ada" }],
            "emailAddresses": [{ "value": "ada@example.com" }]
        }]
    })
    .to_string();
    let people_base = serve_json(people_body);

    // First request is list, second is message meta — use one-shot servers in sequence via custom listener.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind gmail");
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let body = if req.contains("/messages/g1") {
                json!({
                    "id": "g1",
                    "snippet": "yo",
                    "internalDate": "1705312800000",
                    "payload": {
                        "headers": [
                            { "name": "From", "value": "Ada <ada@example.com>" },
                            { "name": "To", "value": "me@example.com" },
                            { "name": "Subject", "value": "Greetings" }
                        ]
                    }
                })
                .to_string()
            } else {
                json!({ "messages": [{ "id": "g1" }] }).to_string()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    let gmail_base = format!("http://{addr}");

    let account = AccountId("personal".into());
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&gmail_secret_key(&account), "tok")
        .unwrap();

    let ab = AddressBookSourceConfig {
        id: "ab-google".into(),
        account_id: account.clone(),
        kind: AddressBookSourceKind::GooglePeople,
        context: ContextKind::Personal,
        name: "People".into(),
        enabled: true,
        url: people_base,
        username: None,
    };
    let mail = MailSourceConfig {
        id: "mail-gmail".into(),
        account_id: account,
        kind: MailSourceKind::Gmail,
        context: ContextKind::Personal,
        name: "Gmail".into(),
        enabled: true,
        url: gmail_base,
        username: None,
        imap_port: None,
        invitation_calendar_id: None,
        invitation_scan: None,
        smtp_host: None,
    };

    let mut index = PersonMailIndex::default();
    let mut cache = MemoryPersonMailCache {
        people: Vec::new(),
        messages: Vec::new(),
    };
    let ab_report = sync_address_book_sources(&[ab], &secrets, &mut index, &mut cache, None);
    assert!(ab_report.errors.is_empty(), "{:?}", ab_report.errors);

    let now = 1_705_320_000;
    let mail_report = sync_mail_sources(&[mail], &secrets, &mut index, &mut cache, now, None);
    assert!(mail_report.errors.is_empty(), "{:?}", mail_report.errors);
    let history = index.history_for(&index.people()[0].id, ContextFilter::Personal, now);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].subject, "Greetings");
}

#[test]
fn imap_mail_sync_uses_secret_store_and_fake_mailbox() {
    let account = AccountId("home".into());
    let source = MailSourceConfig {
        id: "mail-imap".into(),
        account_id: account.clone(),
        kind: MailSourceKind::Imap,
        context: ContextKind::Personal,
        name: "IMAP".into(),
        enabled: true,
        url: "imap.example.com".into(),
        username: Some("joe@example.com".into()),
        imap_port: Some(993),
        invitation_calendar_id: None,
        invitation_scan: None,
        smtp_host: None,
    };

    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&imap_secret_key(&account, &source.id), "s3cret")
        .unwrap();

    let now = 1_800_000_000;
    let fake = FakeImapMailbox {
        messages: vec![MailMessage {
            id: "imap-1".into(),
            source_id: String::new(),
            context: ContextKind::Personal,
            subject: "Invoice".into(),
            snippet: "Please find".into(),
            sent_at_epoch_secs: now - 60,
            from: vec!["vendor@example.com".into()],
            to: vec!["joe@example.com".into()],
            cc: Vec::new(),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        }],
        bodies: Default::default(),
        calendar_mails: Vec::new(),
    };

    let mut index = PersonMailIndex::default();
    index.ensure_person_for_email("Vendor", "vendor@example.com");
    let mut cache = MemoryPersonMailCache {
        people: Vec::new(),
        messages: Vec::new(),
    };

    let report = sync_imap_with_fake(&source, &secrets, &fake, &mut index, &mut cache, now);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(report.synced_mailboxes, 1);

    let person = index.resolve_by_email("vendor@example.com").unwrap();
    let history = index.history_for(&person.id, ContextFilter::All, now);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, "imap-1");
}

#[test]
fn mail_sync_error_preserves_existing_cache_messages() {
    let mut index = PersonMailIndex::default();
    index.ensure_person_for_email("Ada", "ada@example.com");
    index.ingest_mail(vec![MailMessage {
        id: "kept".into(),
        source_id: "mail-graph".into(),
        context: ContextKind::Work,
        subject: "Old".into(),
        snippet: String::new(),
        sent_at_epoch_secs: 1_700_000_000,
        from: vec!["ada@example.com".into()],
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        body: None,
        attachments: Vec::new(),
    }]);

    let mut cache = MemoryPersonMailCache {
        people: index.people().to_vec(),
        messages: index.history_for(
            &index.people()[0].id,
            ContextFilter::All,
            1_700_000_000 + MAIL_HISTORY_WINDOW_SECS / 2,
        ),
    };

    let account = AccountId("work".into());
    let mail = MailSourceConfig {
        id: "mail-graph".into(),
        account_id: account.clone(),
        kind: MailSourceKind::GraphMail,
        context: ContextKind::Work,
        name: "Graph Mail".into(),
        enabled: true,
        url: "http://127.0.0.1:9".into(), // nothing listening
        username: None,
        imap_port: None,
        invitation_calendar_id: None,
        invitation_scan: None,
        smtp_host: None,
    };
    let secrets = InMemorySecretStore::default();
    // missing token -> error, cache untouched in index
    let report = sync_mail_sources(
        &[mail],
        &secrets,
        &mut index,
        &mut cache,
        1_700_000_100,
        None,
    );
    assert_eq!(report.errors.len(), 1);
    assert_eq!(
        index
            .history_for(&index.people()[0].id, ContextFilter::All, 1_700_000_100)
            .len(),
        1
    );
}

#[test]
fn live_carddav_sync_parses_addressbook_query_multistatus() {
    use xbabel_mail::carddav::{CardDavDirectory, LiveCardDavDirectory};

    let vcard = "BEGIN:VCARD\nVERSION:3.0\nFN:Ada Lovelace\nEMAIL:ada@example.com\nEND:VCARD";
    let xml = format!(
        r#"<?xml version="1.0"?>
<d:multistatus xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav">
  <d:response>
    <d:href>/addressbooks/joe/default/ada.vcf</d:href>
    <d:propstat>
      <d:prop>
        <card:address-data><![CDATA[{vcard}]]></card:address-data>
      </d:prop>
      <d:status>HTTP/1.1 200 OK</d:status>
    </d:propstat>
  </d:response>
</d:multistatus>"#
    );
    let base = serve_xml(xml);

    let live = LiveCardDavDirectory {
        url: base,
        username: "joe".into(),
        password: "s3cret".into(),
    };
    let entries = live.list_entries().expect("list");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].display_name, "Ada Lovelace");
    assert_eq!(entries[0].emails, vec!["ada@example.com".to_string()]);
}

fn serve_xml(body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 8192];
        let _ = stream.read(&mut buf);
        let resp = format!(
            "HTTP/1.1 207 Multi-Status\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    });
    format!("http://{addr}/addressbooks/joe/default/")
}

#[test]
fn carddav_address_book_sync_uses_secret_store_and_fake_directory() {
    let account = AccountId("home".into());
    let source = AddressBookSourceConfig {
        id: "ab-carddav".into(),
        account_id: account.clone(),
        kind: AddressBookSourceKind::CardDav,
        context: ContextKind::Personal,
        name: "CardDAV".into(),
        enabled: true,
        url: "https://carddav.example.com/addressbooks/joe/default/".into(),
        username: Some("joe@example.com".into()),
    };

    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&carddav_secret_key(&account, &source.id), "s3cret")
        .unwrap();

    let fake = FakeCardDavDirectory {
        entries: vec![AddressBookEntry {
            source_id: String::new(),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        }],
    };

    let mut index = PersonMailIndex::default();
    let mut cache = MemoryPersonMailCache {
        people: Vec::new(),
        messages: Vec::new(),
    };

    let report = sync_carddav_with_fake(&source, &secrets, &fake, &mut index, &mut cache);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(report.synced_address_books, 1);
    assert_eq!(index.people().len(), 1);
    let person = index.resolve_by_email("ada@example.com").unwrap();
    assert_eq!(person.display_name, "Ada Lovelace");
}

#[test]
fn google_people_sync_populates_person_image_preferring_primary_non_default_photo() {
    let people_body = json!({
        "connections": [
            {
                "names": [{ "displayName": "Ada Lovelace" }],
                "emailAddresses": [{ "value": "ada@example.com" }],
                "photos": [
                    {
                        "url": "https://lh3.googleusercontent.com/default-silhouette.png",
                        "metadata": { "primary": true, "default": true }
                    },
                    {
                        "url": "https://lh3.googleusercontent.com/secondary.png",
                        "metadata": { "primary": false, "default": false }
                    },
                    {
                        "url": "https://lh3.googleusercontent.com/ada-primary.png",
                        "metadata": { "primary": true, "default": false }
                    }
                ]
            },
            {
                "names": [{ "displayName": "Default Only" }],
                "emailAddresses": [{ "value": "silhouette@example.com" }],
                "photos": [
                    {
                        "url": "https://lh3.googleusercontent.com/placeholder.png",
                        "metadata": { "primary": true, "default": true }
                    }
                ]
            }
        ]
    })
    .to_string();
    let people_base = serve_json(people_body);

    let account = AccountId("personal".into());
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&gmail_secret_key(&account), "tok")
        .unwrap();

    let ab = AddressBookSourceConfig {
        id: "ab-google".into(),
        account_id: account,
        kind: AddressBookSourceKind::GooglePeople,
        context: ContextKind::Personal,
        name: "People".into(),
        enabled: true,
        url: people_base,
        username: None,
    };

    let mut index = PersonMailIndex::default();
    let mut cache = MemoryPersonMailCache {
        people: Vec::new(),
        messages: Vec::new(),
    };

    let report = sync_address_book_sources(&[ab], &secrets, &mut index, &mut cache, None);
    assert!(report.errors.is_empty(), "{:?}", report.errors);

    let ada = index.resolve_by_email("ada@example.com").unwrap();
    assert_eq!(
        ada.image.as_deref(),
        Some("https://lh3.googleusercontent.com/ada-primary.png")
    );
    let silhouette = index.resolve_by_email("silhouette@example.com").unwrap();
    assert_eq!(silhouette.image, None);
}

fn serve_binary(status_line: &'static str, content_type: &'static str, body: Vec<u8>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let _ = stream.read(&mut buf);
        let head = format!(
            "HTTP/1.1 {status_line}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(&body);
    });
    format!("http://{addr}")
}

#[test]
fn graph_person_photo_fetch_returns_none_on_404() {
    use xbabel_mail::graph::{GraphPhotoTarget, fetch_graph_person_photo_bytes};

    let base = serve_binary(
        "404 Not Found",
        "application/json",
        br#"{"error":{"code":"ImageNotFound"}}"#.to_vec(),
    );
    let result = fetch_graph_person_photo_bytes(&base, "tok", GraphPhotoTarget::Contact("c-404"))
        .expect("404 should map to Ok(None)");
    assert_eq!(result, None);
}

#[test]
fn graph_person_photo_loader_caches_200_bytes_via_avatar_cache() {
    use std::time::{Duration, UNIX_EPOCH};
    use xbabel_mail::graph::{GraphPhotoTarget, load_graph_person_photo_into_cache};
    use xbabel_store::{AvatarCache, AvatarLookup};

    let png_bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 42];
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().unwrap();
    let expected_bytes = png_bytes.clone();
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).into_owned();
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            expected_bytes.len()
        );
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(&expected_bytes);
        req
    });
    let base = format!("http://{addr}");

    let cache_dir =
        std::env::temp_dir().join(format!("xbabel-mail-avatar-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache_dir);
    let cache = AvatarCache::new(cache_dir.clone());
    let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    let path = load_graph_person_photo_into_cache(
        &base,
        "tok",
        GraphPhotoTarget::User("user-ada"),
        &cache,
        "graph:user:user-ada",
        now,
    )
    .expect("load photo")
    .expect("cached path");

    let req = handle.join().expect("server thread");
    assert!(
        req.starts_with("GET /users/user-ada/photos/240x240/$value "),
        "unexpected request line: {req}"
    );
    assert_eq!(std::fs::read(&path).expect("read cached"), png_bytes);
    assert_eq!(
        cache.lookup("graph:user:user-ada", now),
        AvatarLookup::Hit(path)
    );

    let _ = std::fs::remove_dir_all(&cache_dir);
}
