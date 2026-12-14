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

fn sip_link() -> xbabel_core::MeetingLink {
    xbabel_core::MeetingLink {
        platform: xbabel_core::MeetingPlatform::Sip,
        url: "sip:1002@pbx.example.test".into(),
    }
}

/// A stage that keeps every default of the **Provider** trait.
struct DefaultStage;

impl xbabel_stage::MeetingStageController for DefaultStage {
    fn open_stage(
        &mut self,
        _account_id: &AccountId,
        _link: &xbabel_core::MeetingLink,
    ) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn toggle_mute(&mut self) -> Result<String, xbabel_core::ProviderError> {
        Ok(String::new())
    }

    fn close_stage(&mut self) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }
}

#[test]
fn german_shell_shows_a_mute_without_a_meeting_window_from_the_stage_provider() {
    use xbabel_stage::MeetingStageController;
    let dir = tempfile::tempdir().expect("tempdir");
    let mut stage = xbabel_stage::chromium::ChromiumStageController::new(dir.path().to_path_buf());
    let err = stage.toggle_mute().expect_err("no stage");
    assert_eq!(
        german_hub().settings_shown_message(&err.message),
        "Kein offenes Meeting-Fenster zum Stummschalten"
    );
}

#[test]
fn english_shell_shows_a_sip_link_from_the_stage_provider() {
    use xbabel_stage::MeetingStageController;
    let dir = tempfile::tempdir().expect("tempdir");
    let mut stage = xbabel_stage::chromium::ChromiumStageController::new(dir.path().to_path_buf());
    let err = stage
        .show_borrowed_session(
            &AccountId("sip:pbx:1".into()),
            ContextKind::Work,
            &sip_link(),
            9222,
        )
        .expect_err("SIP");
    assert_eq!(
        english_hub().settings_shown_message(&err.message),
        "SIP calls do not open in the meeting window yet"
    );
}

#[test]
fn english_shell_shows_a_borrowed_session_the_stage_provider_cannot_show() {
    use xbabel_stage::MeetingStageController;
    let err = DefaultStage
        .show_borrowed_session(
            &AccountId("teams:org:1".into()),
            ContextKind::Work,
            &sip_link(),
            9222,
        )
        .expect_err("default");
    assert_eq!(
        english_hub().settings_shown_message(&err.message),
        "The running session cannot be shown in the meeting window"
    );
}

/// The text `xbabel-teams` returns when an Org chat has no live history paging.
const ORG_HISTORY_MISSING: &str = "Org-Conversation-Verlauf fehlt";

#[test]
fn german_shell_shows_a_missing_teams_chat_history_in_plain_words() {
    assert_eq!(
        german_hub().settings_shown_message(ORG_HISTORY_MISSING),
        "Der Chatverlauf lässt sich ohne Verbindung zu Teams nicht laden."
    );
}

#[test]
fn english_shell_shows_a_missing_teams_chat_history_in_plain_words() {
    assert_eq!(
        english_hub().settings_shown_message(ORG_HISTORY_MISSING),
        "The chat history cannot load without a connection to Teams."
    );
}

#[test]
fn english_shell_shows_the_stage_refusals_for_http_and_foreign_borrows() {
    use xbabel_stage::MeetingStageController;
    let dir = tempfile::tempdir().expect("tempdir");
    let mut stage = xbabel_stage::chromium::ChromiumStageController::new(dir.path().to_path_buf());
    let http = stage
        .open_stage_in_context(
            &AccountId("stage:work".into()),
            ContextKind::Work,
            &xbabel_core::MeetingLink {
                platform: xbabel_core::MeetingPlatform::Jitsi,
                url: "http://meet.jit.si/room".into(),
            },
            None,
        )
        .expect_err("http");
    assert_eq!(
        english_hub().settings_shown_message(&http.message),
        "Meeting links open only over https"
    );
    let foreign = stage
        .show_borrowed_session(
            &AccountId("teams:org:1".into()),
            ContextKind::Work,
            &xbabel_core::MeetingLink {
                platform: xbabel_core::MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/room".into(),
            },
            9222,
        )
        .expect_err("foreign");
    assert_eq!(
        english_hub().settings_shown_message(&foreign.message),
        "Only a Teams meeting opens in the Teams session"
    );
}
