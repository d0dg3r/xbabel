//! Seeder für das Screenshot-Profil von xbabel.
//!
//! Schreibt ein komplett fiktives Profil (Konfiguration, SQLite, Avatar-Cache, Keyring-Einträge,
//! vCards für den lokalen Fake-CardDAV) über die echte Store-API von `xbabel-store`.
//! Das Programm (`main.rs`) läuft nur über `reseed.sh` im Jail; die Tests seeden in ein
//! temporäres Profil mit einem In-Memory-Keyring.

mod activity;
mod chats;
mod config;
mod drafts;
mod events;
mod fixtures;
mod isolation;
mod persons;

use std::path::{Path, PathBuf};

use xbabel_core::SecretStore;
use xbabel_store::SqliteHubStore;

pub use isolation::guard_isolation;

/// Wo das Profil liegt: dieselben Dateien, die die **Hub** über XDG findet.
#[derive(Debug, Clone)]
pub struct SeedProfile {
    pub root: PathBuf,
    pub config_file: PathBuf,
    pub sqlite_db: PathBuf,
    pub avatar_dir: PathBuf,
}

impl SeedProfile {
    /// Das XDG-Layout unter `root` (`config/`, `data/`, `cache/`), wie es `lib/jail.sh` setzt.
    pub fn under(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            config_file: root.join("config/xbabel/config.toml"),
            sqlite_db: root.join("data/xbabel/hub.sqlite"),
            avatar_dir: root.join("cache/xbabel/avatars"),
        }
    }
}

/// Schreibt den ganzen fiktiven Seed in `profile`. `assets` enthält `avatars/<slug>.png`.
pub fn seed(
    profile: &SeedProfile,
    secrets: &mut dyn SecretStore,
    assets: &Path,
) -> Result<(), String> {
    config::write_config(&profile.config_file)?;
    config::write_secrets(secrets)?;
    persons::write_vcards(&profile.root.join("dav"))?;
    let mut store =
        SqliteHubStore::open(&profile.sqlite_db).map_err(|e| format!("open sqlite: {e}"))?;
    persons::save_local_person(&mut store)?;
    persons::cache_avatars(&profile.avatar_dir, assets)?;
    events::seed_events(&mut store)?;
    chats::seed_conversations(&mut store)?;
    chats::seed_channels(&mut store)?;
    drafts::seed_drafts(&mut store)?;
    activity::seed_calls(&mut store)?;
    activity::seed_news(&mut store)?;
    Ok(())
}
