//! «Einladungen eintragen in» on the IMAP mail **Account** card (account-calendars 06), and the
//! SMTP server for the replies to its **Invitation**s (09).

use super::*;
use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};
use xbabel_store::InMemorySecretStore;

struct SettingsHub {
    hub: HubController,
    imap_account: AccountId,
    mail_source_id: String,
    work_calendar_id: String,
}

/// A Hub with the IMAP **MailSource** owner@example.com, an iCloud CalDAV **Account** with the
/// writable «Arbeit» and the read-only «Geteilt», a Google **Account** with «Privat», and the
/// ICS feed «Feiertage».
fn hub_with_mail_and_calendars(config_path: Option<std::path::PathBuf>) -> SettingsHub {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        config_path,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let mail_source_id = hub
        .add_imap_mail_source(
            "Postfach",
            "imap.example.com",
            "owner@example.com",
            "s3cret",
            ContextKind::Personal,
            Some(993),
        )
        .expect("imap");
    let calendar_ids = hub
        .add_caldav_sources(
            "iCloud",
            "owner@example.com",
            "app-password",
            ContextKind::Personal,
            vec![
                crate::controller::DiscoveredCalendar {
                    name: "Arbeit".into(),
                    url: "https://caldav.example.com/cal/arbeit/".into(),
                    color_hex: "#F5C542".into(),
                    writable: true,
                },
                crate::controller::DiscoveredCalendar {
                    name: "Geteilt".into(),
                    url: "https://caldav.example.com/cal/geteilt/".into(),
                    color_hex: "#F5C542".into(),
                    writable: false,
                },
            ],
        )
        .expect("caldav");
    hub.add_google_calendar_sources(
        "Google".into(),
        Some("owner@example.com".into()),
        ContextKind::Personal,
        &GoogleOAuthSecret {
            client_id: "client-1".into(),
            client_secret: None,
            refresh_token: "refresh-1".into(),
            token_endpoint: None,
            granted_at_epoch_secs: None,
            scopes: Vec::new(),
        },
        "https://www.googleapis.com/calendar/v3",
        vec![GoogleCalendarInfo {
            id: "primary".into(),
            summary: "Privat".into(),
            primary: true,
            writable: true,
            background_color: None,
        }],
    )
    .expect("google");
    hub.add_ics_source(
        "Feiertage",
        "https://ics.example.com/feiertage.ics",
        ContextKind::Personal,
        "#2DD4BF",
    )
    .expect("ics");
    let imap_account = hub
        .config()
        .mail_sources
        .iter()
        .find(|source| source.id == mail_source_id)
        .expect("mail source")
        .account_id
        .clone();
    SettingsHub {
        hub,
        imap_account,
        mail_source_id,
        work_calendar_id: calendar_ids[0].clone(),
    }
}

#[test]
fn the_imap_account_card_offers_the_writable_caldav_and_google_calendars() {
    let setup = hub_with_mail_and_calendars(None);

    let cards = setup
        .hub
        .settings_invitation_calendar_cards(&setup.imap_account);

    let names: Vec<&str> = cards[0]
        .choices
        .iter()
        .map(|choice| choice.name.as_str())
        .collect();
    assert_eq!(names, vec!["Arbeit", "Privat"]);
}

#[test]
fn the_card_preselects_the_context_default_without_turning_it_on() {
    let mut setup = hub_with_mail_and_calendars(None);
    setup
        .hub
        .set_context_default_calendar(ContextKind::Personal, Some(setup.work_calendar_id.clone()))
        .expect("default");

    let card = setup
        .hub
        .settings_invitation_calendar_cards(&setup.imap_account)
        .remove(0);

    assert_eq!(
        (card.enabled, card.selected_source_id),
        (false, Some(setup.work_calendar_id.clone()))
    );
}

#[test]
fn the_owners_choice_is_saved_and_shown_switched_on() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let mut setup = hub_with_mail_and_calendars(Some(path.clone()));
    let card = setup
        .hub
        .settings_invitation_calendar_cards(&setup.imap_account)
        .remove(0);
    let privat = card.choices[1].source_id.clone();

    setup
        .hub
        .set_mail_invitation_calendar(&setup.mail_source_id, Some(privat.clone()))
        .expect("choose");

    let saved = xbabel_store::load_config(&path).expect("reload");
    assert_eq!(
        saved.mail_sources[0].invitation_calendar_id.as_deref(),
        Some(privat.as_str())
    );
    let shown = setup
        .hub
        .settings_invitation_calendar_cards(&setup.imap_account)
        .remove(0);
    assert_eq!(
        (shown.enabled, shown.selected_source_id),
        (true, Some(privat))
    );
}

#[test]
fn an_english_hub_labels_the_card_add_invitations_to() {
    let mut setup = hub_with_mail_and_calendars(None);
    setup
        .hub
        .set_interface_language(InterfaceLanguage::English)
        .expect("english");

    let card = setup
        .hub
        .settings_invitation_calendar_cards(&setup.imap_account)
        .remove(0);

    assert_eq!(card.label, "Add invitations to");
}

#[test]
fn the_card_shows_the_imap_host_as_the_smtp_host() {
    let setup = hub_with_mail_and_calendars(None);

    let card = setup
        .hub
        .settings_invitation_calendar_cards(&setup.imap_account)
        .remove(0);

    assert_eq!(card.smtp_host, "imap.example.com");
}

#[test]
fn an_smtp_host_typed_on_the_card_is_saved_as_the_override() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let mut setup = hub_with_mail_and_calendars(Some(path.clone()));

    setup
        .hub
        .set_mail_smtp_host(&setup.mail_source_id, " smtp.example.com ")
        .expect("save");

    let saved = xbabel_store::load_config(&path).expect("reload");
    assert_eq!(
        saved.mail_sources[0].smtp_host.as_deref(),
        Some("smtp.example.com")
    );
}

#[test]
fn clearing_the_smtp_host_on_the_card_shows_the_imap_host_again() {
    let mut setup = hub_with_mail_and_calendars(None);
    setup
        .hub
        .set_mail_smtp_host(&setup.mail_source_id, "smtp.example.com")
        .expect("save");

    setup
        .hub
        .set_mail_smtp_host(&setup.mail_source_id, "  ")
        .expect("clear");

    let card = setup
        .hub
        .settings_invitation_calendar_cards(&setup.imap_account)
        .remove(0);
    assert_eq!(card.smtp_host, "imap.example.com");
}

#[test]
fn an_english_hub_labels_the_smtp_host_send_invitation_replies_through() {
    let mut setup = hub_with_mail_and_calendars(None);
    setup
        .hub
        .set_interface_language(InterfaceLanguage::English)
        .expect("english");

    let card = setup
        .hub
        .settings_invitation_calendar_cards(&setup.imap_account)
        .remove(0);

    assert_eq!(card.smtp_host_label, "Send invitation replies through");
}
