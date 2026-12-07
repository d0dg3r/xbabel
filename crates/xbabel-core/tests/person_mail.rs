use xbabel_core::{
    AddressBookEntry, ContextFilter, ContextKind, MAIL_HISTORY_WINDOW_SECS, MailMessage,
    PersonMailIndex, normalize_email,
};

fn entry(source_id: &str, name: &str, emails: &[&str], context: ContextKind) -> AddressBookEntry {
    AddressBookEntry {
        source_id: source_id.into(),
        display_name: name.into(),
        emails: emails.iter().map(|e| (*e).into()).collect(),
        phones: Vec::new(),
        image: None,
        context,
    }
}

fn message(
    id: &str,
    context: ContextKind,
    sent_at_epoch_secs: i64,
    from: &[&str],
    to: &[&str],
    cc: &[&str],
) -> MailMessage {
    MailMessage {
        id: id.into(),
        source_id: "mail-src".into(),
        context,
        subject: id.into(),
        snippet: String::new(),
        sent_at_epoch_secs,
        from: from.iter().map(|e| (*e).into()).collect(),
        to: to.iter().map(|e| (*e).into()).collect(),
        cc: cc.iter().map(|e| (*e).into()).collect(),
        bcc: Vec::new(),
        body: None,
        attachments: Vec::new(),
    }
}

#[test]
fn address_book_entry_phones_attach_to_merged_person() {
    let mut index = PersonMailIndex::default();
    index.ingest_address_book(vec![AddressBookEntry {
        source_id: "ab-carddav".into(),
        display_name: "Ada Lovelace".into(),
        emails: vec!["ada@example.com".into()],
        phones: vec!["+41 79 123 45 67".into(), "sip:ada@example.com".into()],
        image: None,
        context: ContextKind::Personal,
    }]);

    let person = index.resolve_by_email("ada@example.com").unwrap();
    assert_eq!(
        person.phones,
        vec![
            "+41791234567".to_string(),
            "sip:ada@example.com".to_string()
        ]
    );
}

#[test]
fn shared_email_merges_address_book_entries_into_one_person() {
    let mut index = PersonMailIndex::default();
    index.ingest_address_book(vec![
        entry(
            "ab-work",
            "Ada Lovelace",
            &["Ada@Example.com"],
            ContextKind::Work,
        ),
        entry(
            "ab-personal",
            "A. Lovelace",
            &["ada@example.com "],
            ContextKind::Personal,
        ),
    ]);

    let people = index.people();
    assert_eq!(people.len(), 1);
    assert!(
        people[0]
            .emails
            .iter()
            .any(|e| e == &normalize_email("ada@example.com"))
    );
}

#[test]
fn same_display_name_without_shared_email_does_not_merge() {
    let mut index = PersonMailIndex::default();
    index.ingest_address_book(vec![
        entry(
            "ab-1",
            "Alex",
            &["alex.work@example.com"],
            ContextKind::Work,
        ),
        entry(
            "ab-2",
            "Alex",
            &["alex.home@example.com"],
            ContextKind::Personal,
        ),
    ]);

    assert_eq!(index.people().len(), 2);
}

#[test]
fn mail_links_via_from_to_cc_but_not_bcc() {
    let mut index = PersonMailIndex::default();
    index.ingest_address_book(vec![entry(
        "ab-1",
        "Ada",
        &["ada@example.com"],
        ContextKind::Work,
    )]);
    let person_id = index.people()[0].id.clone();

    index.ingest_mail(vec![
        message(
            "from-hit",
            ContextKind::Work,
            1_700_000_000,
            &["ada@example.com"],
            &["me@example.com"],
            &[],
        ),
        message(
            "to-hit",
            ContextKind::Work,
            1_700_000_100,
            &["me@example.com"],
            &["ada@example.com"],
            &[],
        ),
        message(
            "cc-hit",
            ContextKind::Work,
            1_700_000_200,
            &["me@example.com"],
            &["other@example.com"],
            &["ada@example.com"],
        ),
        {
            let mut bcc_only = message(
                "bcc-miss",
                ContextKind::Work,
                1_700_000_300,
                &["me@example.com"],
                &["other@example.com"],
                &[],
            );
            bcc_only.bcc = vec!["ada@example.com".into()];
            bcc_only
        },
    ]);

    let now = 1_700_000_400;
    let history = index.history_for(&person_id, ContextFilter::All, now);
    let ids: Vec<_> = history.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, vec!["cc-hit", "to-hit", "from-hit"]);
    assert!(!ids.contains(&"bcc-miss"));
}

#[test]
fn context_filter_hides_other_context_mail() {
    let mut index = PersonMailIndex::default();
    index.ingest_address_book(vec![entry(
        "ab-1",
        "Ada",
        &["ada@example.com"],
        ContextKind::Work,
    )]);
    let person_id = index.people()[0].id.clone();
    index.ingest_mail(vec![
        message(
            "work-mail",
            ContextKind::Work,
            1_700_000_000,
            &["ada@example.com"],
            &[],
            &[],
        ),
        message(
            "personal-mail",
            ContextKind::Personal,
            1_700_000_050,
            &["ada@example.com"],
            &[],
            &[],
        ),
    ]);

    let now = 1_700_000_100;
    let work_only = index.history_for(&person_id, ContextFilter::Work, now);
    assert_eq!(work_only.len(), 1);
    assert_eq!(work_only[0].id, "work-mail");
}

#[test]
fn history_excludes_mail_older_than_default_window() {
    let mut index = PersonMailIndex::default();
    index.ingest_address_book(vec![entry(
        "ab-1",
        "Ada",
        &["ada@example.com"],
        ContextKind::Work,
    )]);
    let person_id = index.people()[0].id.clone();
    let now = 1_800_000_000_i64;
    let inside = now - (MAIL_HISTORY_WINDOW_SECS / 2);
    let outside = now - MAIL_HISTORY_WINDOW_SECS - 86_400;

    index.ingest_mail(vec![
        message(
            "recent",
            ContextKind::Work,
            inside,
            &["ada@example.com"],
            &[],
            &[],
        ),
        message(
            "stale",
            ContextKind::Work,
            outside,
            &["ada@example.com"],
            &[],
            &[],
        ),
    ]);

    let history = index.history_for(&person_id, ContextFilter::All, now);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, "recent");
}

#[test]
fn shared_email_merge_preserves_non_empty_person_image() {
    let mut index = PersonMailIndex::default();
    index.ingest_address_book(vec![
        AddressBookEntry {
            source_id: "ab-work".into(),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "ab-google".into(),
            display_name: "Ada".into(),
            emails: vec!["Ada@Example.com".into()],
            phones: Vec::new(),
            image: Some("https://lh3.googleusercontent.com/ada.jpg".into()),
            context: ContextKind::Personal,
        },
    ]);

    let person = index.resolve_by_email("ada@example.com").unwrap();
    assert_eq!(
        person.image.as_deref(),
        Some("https://lh3.googleusercontent.com/ada.jpg")
    );
}
