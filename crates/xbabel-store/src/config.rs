//! XDG paths and non-secret `config.toml` persistence for xbabel.

use crate::StoreError;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use xbabel_core::{
    AccountId, AddressBookSourceConfig, CalendarSourceConfig, CalendarSourceKind,
    CallCockpitLayout, ContextKind, HubCallDevices, HubLaunchSection, HubTextSize,
    InterfaceLanguage, MailSourceConfig, MatrixAccountConfig, NewsFeedConfig, NoiseSuppression,
    PluginAccountConfig, ProviderKind, SipEndpointConfig, SlackAccountConfig, TalkAccountConfig,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XdgPaths {
    pub config_file: PathBuf,
    pub sqlite_db: PathBuf,
    pub profiles_dir: PathBuf,
}

impl XdgPaths {
    pub fn resolve() -> Result<Self, StoreError> {
        let proj = ProjectDirs::from("dev", "xbabel", "xbabel")
            .ok_or_else(|| StoreError::new("unable to resolve XDG project directories"))?;
        Ok(Self {
            config_file: proj.config_dir().join("config.toml"),
            sqlite_db: proj.data_local_dir().join("hub.sqlite"),
            profiles_dir: proj.data_local_dir().join("profiles"),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuietHoursConfig {
    pub enabled: bool,
    pub active_start_hour: u8,
    pub active_end_hour: u8,
}

impl Default for QuietHoursConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            active_start_hour: 8,
            active_end_hour: 18,
        }
    }
}

/// Opt-in Babelfish local LLM settings (ADR-0013). Default **disabled**.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BabelfishConfig {
    pub enabled: bool,
    pub ollama_base_url: String,
    pub model: String,
    pub translate_default: String,
}

impl Default for BabelfishConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            ollama_base_url: "http://127.0.0.1:11434".into(),
            model: "llama3.2".into(),
            translate_default: "de-CH".into(),
        }
    }
}

/// Settings area «Transkription» (ADR-0036). Default **off**.
/// The model status is never stored: it comes from the model file each time.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TranscriptionConfig {
    pub enabled: bool,
    /// The chosen model id; `None` until the user picks «Schnell» or «Genau».
    pub model: Option<String>,
    /// Model files the user picked on disk, used in place.
    pub model_files: Vec<TranscriptModelFileConfig>,
    /// The folder models are downloaded to; `None` is [`default_model_folder`].
    pub model_folder: Option<PathBuf>,
    /// «Rechenwerk»: `gpu` or `cpu`; `None` is «Automatisch».
    pub compute: Option<String>,
    /// «CPU-Kerne»; `None` is «Automatisch» (half the cores).
    pub cpu_cores: Option<u16>,
    /// «Sprache»: `de`, `en` or `detect`; `None` follows the **InterfaceLanguage**.
    pub language: Option<String>,
    /// «Startmodus»: `own` or `whole`; `None` is «Aus».
    pub start_mode: Option<String>,
    /// «Rückfall auf eigene Stimme»; `None` is on.
    pub own_voice_fallback: Option<bool>,
    /// «Sprache der Anfrage»: `de` or `en`; `None` is Deutsch + English.
    pub request_language: Option<String>,
    /// «Transkript schreiben»: `on_click`; `None` is right after the **Call**.
    pub write_mode: Option<String>,
    /// «Aufbewahren» in days; `None` is «Immer».
    pub retention_days: Option<u16>,
    /// «Pro Account»: the **Account**s that may not transcribe; every other one may.
    pub forbidden_accounts: Vec<AccountId>,
}

/// The default model folder: the **Hub**'s user data directory, subfolder `models`.
pub fn default_model_folder() -> Option<PathBuf> {
    ProjectDirs::from("dev", "xbabel", "xbabel").map(|proj| proj.data_local_dir().join("models"))
}

/// A model file used in place: the model id and where the file is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptModelFileConfig {
    pub model: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountConfig {
    pub id: AccountId,
    pub display_name: String,
    pub provider: ProviderKind,
    pub context: ContextKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// A missing top-level field takes its value from `HubConfig::default()`: a hand-edited or older
// config.toml must not stop the **Hub** from starting.
#[serde(default)]
pub struct HubConfig {
    pub default_jitsi_base_url: String,
    pub work_default_calendar_id: Option<String>,
    pub personal_default_calendar_id: Option<String>,
    pub work_quiet_hours: QuietHoursConfig,
    #[serde(default = "default_personal_quiet_hours")]
    pub personal_quiet_hours: QuietHoursConfig,
    #[serde(default)]
    pub accounts: Vec<AccountConfig>,
    #[serde(default)]
    pub calendar_sources: Vec<CalendarSourceConfig>,
    #[serde(default)]
    pub address_book_sources: Vec<AddressBookSourceConfig>,
    #[serde(default)]
    pub mail_sources: Vec<MailSourceConfig>,
    #[serde(default)]
    pub sip_endpoints: Vec<SipEndpointConfig>,
    #[serde(default)]
    pub matrix_accounts: Vec<MatrixAccountConfig>,
    #[serde(default)]
    pub slack_accounts: Vec<SlackAccountConfig>,
    #[serde(default)]
    pub talk_accounts: Vec<TalkAccountConfig>,
    #[serde(default)]
    pub plugin_accounts: Vec<PluginAccountConfig>,
    #[serde(default)]
    pub babelfish: BabelfishConfig,
    #[serde(default)]
    pub transcription: TranscriptionConfig,
    #[serde(default)]
    pub interface_language: Option<InterfaceLanguage>,
    #[serde(default)]
    pub hub_text_size: HubTextSize,
    #[serde(default)]
    pub hub_call_devices: HubCallDevices,
    #[serde(default)]
    pub noise_suppression: NoiseSuppression,
    #[serde(default)]
    pub music_mode: bool,
    #[serde(default = "default_mirror_self_view")]
    pub mirror_self_view: bool,
    /// «Jitsi immer in der MeetingStage öffnen»: skip the native Jitsi **Call** path.
    #[serde(default)]
    pub jitsi_always_meeting_stage: bool,
    #[serde(
        default = "default_notification_sound",
        deserialize_with = "deserialize_notification_sound"
    )]
    pub notification_sound: bool,
    #[serde(default)]
    pub start_at_login: bool,
    #[serde(default)]
    pub launch_section: HubLaunchSection,
    #[serde(
        default = "default_sync_interval_minutes",
        deserialize_with = "deserialize_sync_interval_minutes"
    )]
    pub sync_interval_minutes: u16,
    #[serde(default)]
    pub time_zone: String,
    #[serde(default)]
    pub call_cockpit: CallCockpitLayout,
    #[serde(default)]
    pub speed_dials: Vec<SpeedDialConfig>,
    #[serde(default)]
    pub quick_links: Vec<QuickLinkConfig>,
    #[serde(default)]
    pub news_feeds: Vec<NewsFeedConfig>,
}

/// A saved web bookmark shown in the **Today** Quick Links panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickLinkConfig {
    pub id: String,
    pub label: String,
    pub url: String,
    #[serde(default)]
    pub context: Option<ContextKind>,
}

/// A saved dial target on one **Account**. Part of the **Hub** configuration and a **HubBackup**.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeedDialConfig {
    pub id: String,
    pub label: String,
    pub target: String,
    pub account_id: AccountId,
}

fn default_personal_quiet_hours() -> QuietHoursConfig {
    QuietHoursConfig {
        enabled: false,
        active_start_hour: 8,
        active_end_hour: 22,
    }
}

fn default_mirror_self_view() -> bool {
    true
}

fn default_notification_sound() -> bool {
    true
}

fn default_sync_interval_minutes() -> u16 {
    15
}

fn accepted_sync_interval_minutes(value: i64) -> u16 {
    match value {
        5 => 5,
        15 => 15,
        60 => 60,
        _ => 15,
    }
}

fn deserialize_sync_interval_minutes<'de, D>(deserializer: D) -> Result<u16, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct Interval;

    impl<'de> serde::de::Visitor<'de> for Interval {
        type Value = u16;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("5, 15, or 60 minutes")
        }

        fn visit_i64<E>(self, value: i64) -> Result<u16, E>
        where
            E: serde::de::Error,
        {
            Ok(accepted_sync_interval_minutes(value))
        }

        fn visit_u64<E>(self, value: u64) -> Result<u16, E>
        where
            E: serde::de::Error,
        {
            Ok(accepted_sync_interval_minutes(
                i64::try_from(value).unwrap_or(0),
            ))
        }

        fn visit_str<E>(self, value: &str) -> Result<u16, E>
        where
            E: serde::de::Error,
        {
            Ok(value
                .parse::<i64>()
                .map(accepted_sync_interval_minutes)
                .unwrap_or(15))
        }
    }

    deserializer.deserialize_any(Interval)
}

fn deserialize_notification_sound<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct SoundSwitch;

    impl<'de> serde::de::Visitor<'de> for SoundSwitch {
        type Value = bool;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a sound switch")
        }

        fn visit_bool<E>(self, value: bool) -> Result<bool, E>
        where
            E: serde::de::Error,
        {
            Ok(value)
        }

        fn visit_str<E>(self, _value: &str) -> Result<bool, E>
        where
            E: serde::de::Error,
        {
            Ok(true)
        }

        fn visit_i64<E>(self, _value: i64) -> Result<bool, E>
        where
            E: serde::de::Error,
        {
            Ok(true)
        }

        fn visit_u64<E>(self, _value: u64) -> Result<bool, E>
        where
            E: serde::de::Error,
        {
            Ok(true)
        }

        fn visit_unit<E>(self) -> Result<bool, E>
        where
            E: serde::de::Error,
        {
            Ok(true)
        }
    }

    deserializer.deserialize_any(SoundSwitch)
}

impl Default for HubConfig {
    fn default() -> Self {
        Self {
            default_jitsi_base_url: "https://meet.jit.si".into(),
            work_default_calendar_id: None,
            personal_default_calendar_id: None,
            work_quiet_hours: QuietHoursConfig::default(),
            personal_quiet_hours: default_personal_quiet_hours(),
            accounts: Vec::new(),
            calendar_sources: Vec::new(),
            address_book_sources: Vec::new(),
            mail_sources: Vec::new(),
            sip_endpoints: Vec::new(),
            matrix_accounts: Vec::new(),
            slack_accounts: Vec::new(),
            talk_accounts: Vec::new(),
            plugin_accounts: Vec::new(),
            babelfish: BabelfishConfig::default(),
            transcription: TranscriptionConfig::default(),
            interface_language: None,
            hub_text_size: HubTextSize::Standard,
            hub_call_devices: HubCallDevices::default(),
            noise_suppression: NoiseSuppression::Auto,
            music_mode: false,
            mirror_self_view: true,
            jitsi_always_meeting_stage: false,
            notification_sound: true,
            start_at_login: false,
            launch_section: HubLaunchSection::Today,
            sync_interval_minutes: 15,
            time_zone: String::new(),
            call_cockpit: CallCockpitLayout::default(),
            speed_dials: Vec::new(),
            quick_links: Vec::new(),
            news_feeds: Vec::new(),
        }
    }
}

pub fn load_config(path: &Path) -> Result<HubConfig, StoreError> {
    match std::fs::read_to_string(path) {
        Ok(raw) => toml::from_str(&raw)
            // Drop first: when the Personal source shared its id with the Org source, the Org
            // source keeps the id its stored **UnifiedEvent**s already name.
            .map(without_teams_personal_calendar_sources)
            .map(with_unique_calendar_source_ids)
            .map_err(|err| {
                StoreError::new(format!("parse config {} failed: {err}", path.display()))
            }),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(HubConfig::default()),
        Err(err) => Err(StoreError::new(format!(
            "read config {} failed: {err}",
            path.display()
        ))),
    }
}

/// Where a recovering load took the configuration from instead of `config.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveredFrom {
    /// `config.toml.bak`, the file the last save replaced.
    Backup(PathBuf),
    /// `HubConfig::default()`: neither file could be used.
    Defaults,
}

/// What a recovering load did because `config.toml` could not be used as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigRecovery {
    /// Where the file that did not parse was moved; `None` when it was left in place
    /// (it could not be read, or the move failed).
    pub broken: Option<PathBuf>,
    pub from: RecoveredFrom,
}

/// Like [`load_config`], but never fails: a `config.toml` that does not parse is moved to
/// `config.toml.broken-<unix seconds>`, then `config.toml.bak` is tried, then defaults.
/// Nothing is deleted, and nothing is written until the **Hub** saves.
pub fn load_config_recovering(path: &Path) -> (HubConfig, Option<ConfigRecovery>) {
    let unreadable = match load_config(path) {
        Ok(config) => return (config, None),
        Err(_) => std::fs::read_to_string(path).is_err(),
    };
    // A file that cannot be read (permissions) is left where it is.
    let broken = (!unreadable).then(|| {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs());
        let moved = path_with_suffix(path, &format!(".broken-{secs}"));
        std::fs::rename(path, &moved).ok().map(|()| moved)
    });
    let backup = config_backup_path(path);
    let (config, from) = match std::fs::read_to_string(&backup)
        .ok()
        .and_then(|raw| toml::from_str::<HubConfig>(&raw).ok())
    {
        Some(config) => (repaired(config), RecoveredFrom::Backup(backup)),
        None => (HubConfig::default(), RecoveredFrom::Defaults),
    };
    (
        config,
        Some(ConfigRecovery {
            broken: broken.flatten(),
            from,
        }),
    )
}

fn repaired(config: HubConfig) -> HubConfig {
    with_unique_calendar_source_ids(without_teams_personal_calendar_sources(config))
}

/// The first number from `start` upward that, put after `prefix`, gives an id `held` rejects.
/// `len() + 1` alone repeats a number once an **Account** and its sources were removed, and
/// two **Account**s with one id share their secrets in the keyring.
fn first_free_number(start: usize, prefix: &str, held: impl Fn(&str) -> bool) -> usize {
    (start..)
        .find(|n| !held(&format!("{prefix}{n}")))
        .expect("an unbounded range always yields a free number")
}

/// The first `<prefix>-<n>` from `len() + 1` upward that no **CalendarSource** holds.
pub fn unused_calendar_source_id(sources: &[CalendarSourceConfig], prefix: &str) -> String {
    let prefix = format!("{prefix}-");
    let n = first_free_number(sources.len() + 1, &prefix, |id| {
        sources.iter().any(|source| source.id == id)
    });
    format!("{prefix}{n}")
}

/// The first number from `start` upward that, put after `account_prefix`, gives an id no
/// **Account** in `config` holds. The source an add creates beside its **Account**
/// (`src-imap-<n>` beside `imap-<n>`) takes the same number, so it is free as well.
pub fn unused_id_number(config: &HubConfig, start: usize, account_prefix: &str) -> usize {
    first_free_number(start, account_prefix, |id| {
        config.accounts.iter().any(|account| account.id.0 == id)
    })
}

/// Drops every Outlook/Teams **CalendarSource** of a Teams Personal **Account**. The Personal
/// Teams page never holds a calendar-scoped Graph token, so such a source could only report
/// the token error on every sync. A Context default calendar that named a dropped source is
/// cleared. The file changes only when the Hub saves.
fn without_teams_personal_calendar_sources(mut config: HubConfig) -> HubConfig {
    let personal: Vec<AccountId> = config
        .accounts
        .iter()
        .filter(|account| account.provider == ProviderKind::TeamsPersonal)
        .map(|account| account.id.clone())
        .collect();
    let (dropped, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut config.calendar_sources)
        .into_iter()
        .partition(|source| {
            source.kind == CalendarSourceKind::OutlookTeams && personal.contains(&source.account_id)
        });
    for (context, default) in [
        (ContextKind::Work, &mut config.work_default_calendar_id),
        (
            ContextKind::Personal,
            &mut config.personal_default_calendar_id,
        ),
    ] {
        let named = |source: &CalendarSourceConfig| default.as_ref() == Some(&source.id);
        // The Org source of the owner's config shared its id with the Personal one; a
        // default that still names a kept source of its Context stays.
        if dropped.iter().any(named)
            && !kept
                .iter()
                .any(|source| named(source) && source.context == context)
        {
            *default = None;
        }
    }
    config.calendar_sources = kept;
    config
}

/// A **CalendarSource** whose id an earlier one already holds gets a free id; the first keeps it.
/// Configs written before ids were checked can hold the same id twice, which sent one
/// **Account**'s events and RSVPs to the other. The file changes only when the Hub saves.
fn with_unique_calendar_source_ids(mut config: HubConfig) -> HubConfig {
    for index in 1..config.calendar_sources.len() {
        let (earlier, rest) = config.calendar_sources.split_at(index);
        if earlier.iter().any(|source| source.id == rest[0].id) {
            let id = &rest[0].id;
            let prefix = id
                .rsplit_once('-')
                .filter(|(_, n)| n.parse::<u32>().is_ok())
                .map_or(id.as_str(), |(prefix, _)| prefix)
                .to_string();
            config.calendar_sources[index].id =
                unused_calendar_source_id(&config.calendar_sources, &prefix);
        }
    }
    config
}

pub fn save_config(path: &Path, config: &HubConfig) -> Result<(), StoreError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        crate::private_files::private_dir_all(parent)
            .map_err(|err| StoreError::new(format!("create config dir failed: {err}")))?;
    }
    let body = toml::to_string_pretty(config)
        .map_err(|err| StoreError::new(format!("serialize config failed: {err}")))?;
    replace_file(path, body.as_bytes())
        .map_err(|err| StoreError::new(format!("write config {} failed: {err}", path.display())))
}

/// `<path>.bak`: the file `path` held before the last save replaced it.
pub fn config_backup_path(path: &Path) -> PathBuf {
    path_with_suffix(path, ".bak")
}

fn path_with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

/// Writes `bytes` beside `path`, flushes them, keeps the old file as `.bak`, then renames the
/// new file over `path`. A crash before the rename leaves `path` as it was; a failure removes
/// the temporary file.
fn replace_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = path_with_suffix(path, &format!(".tmp.{}", std::process::id()));
    let written = (|| {
        let mut file = crate::private_files::create_private(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()
    })();
    if let Err(err) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }
    let backup = config_backup_path(path);
    if path.exists()
        && let Err(err) =
            std::fs::copy(path, &backup).and_then(|_| crate::private_files::private_file(&backup))
    {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }
    if let Some(dir) = path.parent().and_then(|dir| std::fs::File::open(dir).ok()) {
        let _ = dir.sync_all();
    }
    Ok(())
}
