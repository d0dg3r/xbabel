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

use crate::activity::FEED_TITLE;
use crate::fixtures::{
    CALDAV_HOME, CALDAV_WORK, CARDDAV_HOME, CARDDAV_WORK, DAV, FAKE_SECRET, ICS_HOME, MATRIX, SIP,
    TEAMS, account, contact_name,
};
use crate::language::{SeedLanguage, Tr, tr};

const COMPANY: Tr = tr("Beispiel AG", "Example Corp");
const MATRIX_NAME: Tr = tr("Matrix privat", "Matrix personal");
const BOOK_WORK: Tr = tr("Kontakte Arbeit", "Work contacts");
const BOOK_HOME: Tr = tr("Kontakte privat", "Personal contacts");
const CALENDAR_WORK: Tr = tr("Kalender Arbeit", "Work calendar");
const CALENDAR_HOME: Tr = tr("Kalender privat", "Personal calendar");
const WASTE: Tr = tr("Abfallkalender", "Waste collection");
const OFFICE_PHONE: Tr = tr("Bürotelefon", "Office phone");
/// Login-Name des fiktiven Nutzers bei CalDAV / CardDAV.
pub(crate) const USER: Tr = tr("mila.muster", "mila.sample");
/// Dateiname des ICS-Feeds auf dem Fake-Server.
pub(crate) const WASTE_FEED: Tr = tr("abfall", "waste");

pub(crate) fn write_config(path: &Path, language: SeedLanguage) -> Result<(), String> {
    let mut config = HubConfig {
        time_zone: "Europe/Zurich".into(),
        launch_section: HubLaunchSection::Today,
        default_jitsi_base_url: "https://meet.example.org".into(),
        work_default_calendar_id: Some("seed-cal-work".into()),
        personal_default_calendar_id: Some("seed-cal-home".into()),
        ..HubConfig::default()
    };
    config.accounts = accounts(language);
    config.matrix_accounts = vec![MatrixAccountConfig {
        id: "seed-matrix-src".into(),
        account_id: account(MATRIX),
        context: ContextKind::Personal,
        name: MATRIX_NAME.get(language).into(),
        enabled: true,
        homeserver_url: "https://matrix.example.org".into(),
        user_id: format!("@{}:example.org", USER.get(language)),
        device_id: "SEEDDEVICE".into(),
    }];
    config.calendar_sources = calendar_sources(language);
    config.address_book_sources = vec![
        address_book(
            "seed-book-work",
            CARDDAV_WORK,
            ContextKind::Work,
            BOOK_WORK.get(language),
            "work",
            language,
        ),
        address_book(
            "seed-book-home",
            CARDDAV_HOME,
            ContextKind::Personal,
            BOOK_HOME.get(language),
            "home",
            language,
        ),
    ];
    config.sip_endpoints = vec![SipEndpointConfig {
        id: "seed-sip-endpoint".into(),
        account_id: account(SIP),
        context: ContextKind::Work,
        name: OFFICE_PHONE.get(language).into(),
        enabled: true,
        registrar: "sip:pbx.example.com".into(),
        username: "1001".into(),
        transport: SipTransport::Udp,
        stun_url: None,
    }];
    config.speed_dials = vec![
        speed_dial(
            "seed-dial-1",
            contact_name("anna", language),
            "+41 79 000 00 01",
        ),
        speed_dial(
            "seed-dial-2",
            tr("Empfang", "Reception").get(language),
            "+41 79 000 00 00",
        ),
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
            tr("Vereinsseite", "Club website").get(language),
            tr("https://verein.example.org", "https://club.example.org").get(language),
            ContextKind::Personal,
        ),
    ];
    config.news_feeds = vec![NewsFeedConfig {
        id: "seed-feed-1".into(),
        url: format!("{DAV}/news/rss.xml"),
        title: Some(FEED_TITLE.get(language).into()),
        category: Some(tr("Intern", "Internal").get(language).into()),
        context: ContextKind::Work,
        enabled: true,
    }];
    save_config(path, &config).map_err(|e| format!("save config: {e}"))
}

fn accounts(language: SeedLanguage) -> Vec<AccountConfig> {
    let acc = |id: &str, name: Tr, provider: ProviderKind, context| AccountConfig {
        id: account(id),
        display_name: name.get(language).into(),
        provider,
        context,
    };
    let plugin = |name: &str| ProviderKind::ExternalPlugin(name.into());
    vec![
        acc(TEAMS, COMPANY, ProviderKind::TeamsOrg, ContextKind::Work),
        acc(
            MATRIX,
            MATRIX_NAME,
            ProviderKind::Matrix,
            ContextKind::Personal,
        ),
        acc(
            CARDDAV_WORK,
            BOOK_WORK,
            plugin("carddav"),
            ContextKind::Work,
        ),
        acc(
            CARDDAV_HOME,
            BOOK_HOME,
            plugin("carddav"),
            ContextKind::Personal,
        ),
        acc(
            CALDAV_WORK,
            CALENDAR_WORK,
            plugin("caldav"),
            ContextKind::Work,
        ),
        acc(
            CALDAV_HOME,
            CALENDAR_HOME,
            plugin("caldav"),
            ContextKind::Personal,
        ),
        acc(ICS_HOME, WASTE, plugin("ics"), ContextKind::Personal),
        acc(SIP, OFFICE_PHONE, ProviderKind::Sip, ContextKind::Work),
    ]
}

fn calendar_sources(language: SeedLanguage) -> Vec<CalendarSourceConfig> {
    let cal = |id: &str, acc_id: &str, kind, context, name: Tr, color: &str, url: String| {
        CalendarSourceConfig {
            id: id.into(),
            account_id: account(acc_id),
            kind,
            context,
            name: name.get(language).into(),
            color_hex: color.into(),
            enabled: true,
            writable: kind == CalendarSourceKind::CalDav,
            url,
            username: (kind == CalendarSourceKind::CalDav).then(|| USER.get(language).into()),
        }
    };
    vec![
        cal(
            "seed-cal-work",
            CALDAV_WORK,
            CalendarSourceKind::CalDav,
            ContextKind::Work,
            tr("Arbeit", "Work"),
            "#4F8BE8",
            format!("{DAV}/caldav/work/"),
        ),
        cal(
            "seed-cal-home",
            CALDAV_HOME,
            CalendarSourceKind::CalDav,
            ContextKind::Personal,
            tr("Privat", "Personal"),
            "#3FB37F",
            format!("{DAV}/caldav/home/"),
        ),
        cal(
            "seed-cal-ics",
            ICS_HOME,
            CalendarSourceKind::IcsFeed,
            ContextKind::Personal,
            WASTE,
            "#D4A84B",
            format!("{DAV}/ics/{}.ics", WASTE_FEED.get(language)),
        ),
    ]
}

fn address_book(
    id: &str,
    acc_id: &str,
    context: ContextKind,
    name: &str,
    slug: &str,
    language: SeedLanguage,
) -> AddressBookSourceConfig {
    AddressBookSourceConfig {
        id: id.into(),
        account_id: account(acc_id),
        kind: AddressBookSourceKind::CardDav,
        context,
        name: name.into(),
        enabled: true,
        url: format!("{DAV}/carddav/{slug}/"),
        username: Some(USER.get(language).into()),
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
