//! A **Provider** error reaches the shell through `settings_shown_message` in plain words:
//! the real **Provider** text goes in, the catalog sentence comes out.
use super::*;
use xbabel_calendar::caldav::CalDavEventWrite;
use xbabel_calendar::google::GoogleEventWrite;
use xbabel_calendar::outlook::OutlookEventWrite;
use xbabel_calendar::sync::{
    rsvp_on_source, write_event_to_source, write_google_event_to_source,
    write_outlook_event_to_source,
};
use xbabel_core::{
    AccountId, CalendarSourceConfig, CalendarSourceKind, InMemorySecretStore, RsvpStatus,
};

fn read_only_holidays() -> CalendarSourceConfig {
    CalendarSourceConfig {
        id: "src-holidays".into(),
        account_id: AccountId("ics:holidays".into()),
        kind: CalendarSourceKind::IcsFeed,
        context: ContextKind::Personal,
        name: "Feiertage".into(),
        color_hex: "#888888".into(),
        enabled: true,
        writable: false,
        url: "https://example.test/holidays.ics".into(),
        username: None,
    }
}

#[test]
fn english_shell_shows_a_read_only_source_write_from_the_calendar_provider() {
    let err = write_event_to_source(
        &read_only_holidays(),
        &InMemorySecretStore::default(),
        &CalDavEventWrite::default(),
    )
    .expect_err("read-only");
    assert_eq!(
        english_hub().settings_shown_message(&err),
        "Calendar source 'Feiertage' is read-only and cannot be changed"
    );
}

#[test]
fn english_shell_shows_a_read_only_source_rsvp_from_the_calendar_provider() {
    let err = rsvp_on_source(
        &read_only_holidays(),
        &InMemorySecretStore::default(),
        "uid",
        "Blocked",
        0,
        3600,
        "joe@example.test",
        RsvpStatus::Accepted,
        None,
    )
    .expect_err("read-only");
    assert_eq!(
        english_hub().settings_shown_message(&err),
        "Calendar source 'Feiertage' is read-only and cannot answer invitations"
    );
}

#[test]
fn english_shell_shows_an_outlook_write_on_another_source_from_the_calendar_provider() {
    let err = write_outlook_event_to_source(
        &read_only_holidays(),
        &InMemorySecretStore::default(),
        &OutlookEventWrite {
            event_id: None,
            title: "Blocked".into(),
            start_epoch_secs: 0,
            end_epoch_secs: 3600,
            description: None,
            location: None,
            create_teams_meeting: false,
        },
    )
    .expect_err("not Outlook");
    assert_eq!(
        english_hub().settings_shown_message(&err),
        "Calendar source 'Feiertage' cannot write to an Outlook or Teams calendar"
    );
}

#[test]
fn english_shell_shows_a_google_write_on_another_source_from_the_calendar_provider() {
    let err = write_google_event_to_source(
        &read_only_holidays(),
        &InMemorySecretStore::default(),
        &GoogleEventWrite {
            event_id: None,
            ical_uid: "uid".into(),
            title: "Blocked".into(),
            start_epoch_secs: 0,
            end_epoch_secs: 3600,
            description: None,
            location: None,
            create_meet_link: false,
        },
    )
    .expect_err("not Google");
    assert_eq!(
        english_hub().settings_shown_message(&err),
        "Calendar source 'Feiertage' is not a writable Google calendar"
    );
}
