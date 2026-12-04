//! XDG paths and non-secret `config.toml` persistence for xbabel.

use crate::StoreError;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use xbabel_core::{
    AccountId, AddressBookSourceConfig, CalendarSourceConfig, CallCockpitLayout, ContextKind,
    HubCallDevices, HubLaunchSection, HubTextSize, InterfaceLanguage, MailSourceConfig,
    MatrixAccountConfig, NoiseSuppression, PluginAccountConfig, ProviderKind, SipEndpointConfig,
    SlackAccountConfig, TalkAccountConfig,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountConfig {
    pub id: AccountId,
    pub display_name: String,
    pub provider: ProviderKind,
    pub context: ContextKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
    #[serde(
        default = "default_notification_sound",
        deserialize_with = "deserialize_notification_sound"
    )]
    pub notification_sound: bool,
    #[serde(default)]
    pub start_at_login: bool,
    #[serde(default)]
    pub launch_section: HubLaunchSection,
    #[serde(default)]
    pub call_cockpit: CallCockpitLayout,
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
            interface_language: None,
            hub_text_size: HubTextSize::Standard,
            hub_call_devices: HubCallDevices::default(),
            noise_suppression: NoiseSuppression::Auto,
            music_mode: false,
            mirror_self_view: true,
            notification_sound: true,
            start_at_login: false,
            launch_section: HubLaunchSection::Today,
            call_cockpit: CallCockpitLayout::default(),
        }
    }
}

pub fn load_config(path: &Path) -> Result<HubConfig, StoreError> {
    match std::fs::read_to_string(path) {
        Ok(raw) => toml::from_str(&raw).map_err(|err| {
            StoreError::new(format!("parse config {} failed: {err}", path.display()))
        }),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(HubConfig::default()),
        Err(err) => Err(StoreError::new(format!(
            "read config {} failed: {err}",
            path.display()
        ))),
    }
}

pub fn save_config(path: &Path, config: &HubConfig) -> Result<(), StoreError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|err| StoreError::new(format!("create config dir failed: {err}")))?;
    }
    let body = toml::to_string_pretty(config)
        .map_err(|err| StoreError::new(format!("serialize config failed: {err}")))?;
    std::fs::write(path, body)
        .map_err(|err| StoreError::new(format!("write config {} failed: {err}", path.display())))
}
