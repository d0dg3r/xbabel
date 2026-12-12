//! An IMAP **MailSource** may carry an **InvitationCalendar** (account-calendars 06) and an SMTP
//! host for the replies to its **Invitation**s (09).

use xbabel_core::MailSourceConfig;

#[test]
fn a_mail_source_saved_without_an_invitation_calendar_loads_as_none() {
    let saved = r#"{
        "id": "src-mail-1",
        "account_id": "imap-1",
        "kind": "Imap",
        "context": "Personal",
        "name": "Postfach",
        "enabled": true,
        "url": "imap.example.com",
        "username": "owner@example.com",
        "imap_port": 993
    }"#;

    let source: MailSourceConfig = serde_json::from_str(saved).expect("loads");

    assert_eq!(source.invitation_calendar_id, None);
}

#[test]
fn a_mail_source_saved_without_an_smtp_host_loads_as_none() {
    let saved = r#"{
        "id": "src-mail-1",
        "account_id": "imap-1",
        "kind": "Imap",
        "context": "Personal",
        "name": "Postfach",
        "enabled": true,
        "url": "imap.example.com",
        "username": "owner@example.com"
    }"#;

    let source: MailSourceConfig = serde_json::from_str(saved).expect("loads");

    assert_eq!(source.smtp_host, None);
}
