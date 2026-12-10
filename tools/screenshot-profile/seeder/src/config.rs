//! `config.toml` des Profils: **Account**s, Quellen, **SpeedDial**s, Quick Links, NewsFeed.
//! Geschrieben über `save_config`, wie die **Hub** selbst speichert.

use std::path::Path;

use xbabel_core::SecretStore;
use xbabel_core::domain::{
    AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig, CalendarSourceKind,
    ContextKind, HubLaunchSection, MatrixAccountConfig, ProviderKind, SipEndpointConfig,
    SipTransport,
};
use xbabel_core::news::NewsFeedConfig;
use xbabel_store::{AccountConfig, HubConfig, QuickLinkConfig, SpeedDialConfig, save_config};

use crate::fixtures::{
    CALDAV_HOME, CALDAV_WORK, CARDDAV_HOME, CARDDAV_WORK, DAV, FAKE_SECRET, ICS_HOME, MATRIX, SIP,
    TEAMS, account,
};

pub(crate) fn write_config(path: &Path) -> Result<(), String> {
    let mut config = HubConfig {
        time_zone: "Europe/Zurich".into(),
        launch_section: HubLaunchSection::Today,
        default_jitsi_base_url: "https://meet.example.org".into(),
        work_default_calendar_id: Some("seed-cal-work".into()),
        personal_default_calendar_id: Some("seed-cal-home".into()),
        ..HubConfig::default()
    };
    config.accounts = accounts();
    config.matrix_accounts = vec![MatrixAccountConfig {
        id: "seed-matrix-src".into(),
        account_id: account(MATRIX),
        context: ContextKind::Personal,
        name: "Matrix privat".into(),
        enabled: true,
        homeserver_url: "https://matrix.example.org".into(),
        user_id: "@mila.muster:example.org".into(),
        device_id: "SEEDDEVICE".into(),
    }];
    config.calendar_sources = calendar_sources();
    config.address_book_sources = vec![
        address_book(
            "seed-book-work",
            CARDDAV_WORK,
            ContextKind::Work,
            "Kontakte Arbeit",
            "work",
        ),
        address_book(
            "seed-book-home",
            CARDDAV_HOME,
            ContextKind::Personal,
            "Kontakte privat",
            "home",
        ),
    ];
    config.sip_endpoints = vec![SipEndpointConfig {
        id: "seed-sip-endpoint".into(),
        account_id: account(SIP),
        context: ContextKind::Work,
        name: "Bürotelefon".into(),
        enabled: true,
        registrar: "sip:pbx.example.com".into(),
        username: "1001".into(),
        transport: SipTransport::Udp,
        stun_url: None,
    }];
    config.speed_dials = vec![
        speed_dial("seed-dial-1", "Anna Beispiel", "+41 79 000 00 01"),
        speed_dial("seed-dial-2", "Empfang", "+41 79 000 00 00"),
    ];
    config.quick_links = vec![
        quick_link(
            "seed-link-1",
            "Intranet",
            "https://intranet.example.com",
            ContextKind::Work,
        ),
        quick_link(
            "seed-link-2",
            "Vereinsseite",
            "https://verein.example.org",
            ContextKind::Personal,
        ),
    ];
    config.news_feeds = vec![NewsFeedConfig {
        id: "seed-feed-1".into(),
        url: format!("{DAV}/news/rss.xml"),
        title: Some("Beispiel-News".into()),
        category: Some("Intern".into()),
        context: ContextKind::Work,
        enabled: true,
    }];
    save_config(path, &config).map_err(|e| format!("save config: {e}"))
}

fn accounts() -> Vec<AccountConfig> {
    let acc = |id: &str, name: &str, provider: ProviderKind, context| AccountConfig {
        id: account(id),
        display_name: name.into(),
        provider,
        context,
    };
    let plugin = |name: &str| ProviderKind::ExternalPlugin(name.into());
    vec![
        acc(
            TEAMS,
            "Beispiel AG",
            ProviderKind::TeamsOrg,
            ContextKind::Work,
        ),
        acc(
            MATRIX,
            "Matrix privat",
            ProviderKind::Matrix,
            ContextKind::Personal,
        ),
        acc(
            CARDDAV_WORK,
            "Kontakte Arbeit",
            plugin("carddav"),
            ContextKind::Work,
        ),
        acc(
            CARDDAV_HOME,
            "Kontakte privat",
            plugin("carddav"),
            ContextKind::Personal,
        ),
        acc(
            CALDAV_WORK,
            "Kalender Arbeit",
            plugin("caldav"),
            ContextKind::Work,
        ),
        acc(
            CALDAV_HOME,
            "Kalender privat",
            plugin("caldav"),
            ContextKind::Personal,
        ),
        acc(
            ICS_HOME,
            "Abfallkalender",
            plugin("ics"),
            ContextKind::Personal,
        ),
        acc(SIP, "Bürotelefon", ProviderKind::Sip, ContextKind::Work),
    ]
}

fn calendar_sources() -> Vec<CalendarSourceConfig> {
    let cal = |id: &str, acc_id: &str, kind, context, name: &str, color: &str, url: String| {
        CalendarSourceConfig {
            id: id.into(),
            account_id: account(acc_id),
            kind,
            context,
            name: name.into(),
            color_hex: color.into(),
            enabled: true,
            writable: kind == CalendarSourceKind::CalDav,
            url,
            username: (kind == CalendarSourceKind::CalDav).then(|| "mila.muster".into()),
        }
    };
    vec![
        cal(
            "seed-cal-work",
            CALDAV_WORK,
            CalendarSourceKind::CalDav,
            ContextKind::Work,
            "Arbeit",
            "#4F8BE8",
            format!("{DAV}/caldav/work/"),
        ),
        cal(
            "seed-cal-home",
            CALDAV_HOME,
            CalendarSourceKind::CalDav,
            ContextKind::Personal,
            "Privat",
            "#3FB37F",
            format!("{DAV}/caldav/home/"),
        ),
        cal(
            "seed-cal-ics",
            ICS_HOME,
            CalendarSourceKind::IcsFeed,
            ContextKind::Personal,
            "Abfallkalender",
            "#D4A84B",
            format!("{DAV}/ics/abfall.ics"),
        ),
    ]
}

fn address_book(
    id: &str,
    acc_id: &str,
    context: ContextKind,
    name: &str,
    slug: &str,
) -> AddressBookSourceConfig {
    AddressBookSourceConfig {
        id: id.into(),
        account_id: account(acc_id),
        kind: AddressBookSourceKind::CardDav,
        context,
        name: name.into(),
        enabled: true,
        url: format!("{DAV}/carddav/{slug}/"),
        username: Some("mila.muster".into()),
    }
}

fn speed_dial(id: &str, label: &str, target: &str) -> SpeedDialConfig {
    SpeedDialConfig {
        id: id.into(),
        label: label.into(),
        target: target.into(),
        account_id: account(SIP),
    }
}

fn quick_link(id: &str, label: &str, url: &str, context: ContextKind) -> QuickLinkConfig {
    QuickLinkConfig {
        id: id.into(),
        label: label.into(),
        url: url.into(),
        context: Some(context),
    }
}

/// Das fiktive Passwort für jede Quelle mit Login. Im Jail landet es im privaten Keyring.
pub(crate) fn write_secrets(secrets: &mut dyn SecretStore) -> Result<(), String> {
    let keys = [
        format!("carddav:{CARDDAV_WORK}:seed-book-work"),
        format!("carddav:{CARDDAV_HOME}:seed-book-home"),
        format!("caldav:{CALDAV_WORK}"),
        format!("caldav:{CALDAV_HOME}"),
        format!("sip:{SIP}:seed-sip-endpoint"),
    ];
    for key in keys {
        secrets
            .set_secret(&key, FAKE_SECRET)
            .map_err(|e| format!("secret {key}: {}", e.message))?;
    }
    Ok(())
}
