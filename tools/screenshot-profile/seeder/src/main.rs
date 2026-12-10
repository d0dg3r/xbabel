//! `xbabel-screenshot-seeder <seed-assets-dir> [de|en]`: seedet das Screenshot-Profil,
//! Inhalte auf Deutsch (Default) oder Englisch.
//!
//! Aufruf nur über `reseed.sh` (läuft im Jail): XDG_* zeigen dort in `profile/`, D-Bus und
//! Keyring sind privat. Sonst bricht das Programm ab, bevor es etwas schreibt.

use std::path::PathBuf;
use std::process::ExitCode;

use xbabel_screenshot_seeder::{SeedLanguage, SeedProfile, guard_isolation, seed_in};
use xbabel_store::{AvatarCache, OsKeyringSecretStore, XdgPaths};

fn main() -> ExitCode {
    match run() {
        Ok(root) => {
            println!("seeded profile at {}", root.display());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("xbabel-screenshot-seeder: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<PathBuf, String> {
    let mut args = std::env::args().skip(1);
    let assets = args
        .next()
        .map(PathBuf::from)
        .ok_or("usage: xbabel-screenshot-seeder <seed-assets-dir> [de|en]")?;
    let language = SeedLanguage::from_arg(args.next().as_deref())?;
    let root = guard_isolation(|name| std::env::var(name).ok())?;
    // Dieselben Pfade, die die Hub über XDG auflöst — und keiner davon ausserhalb des Profils.
    let xdg = XdgPaths::resolve().map_err(|e| format!("resolve XDG paths: {e}"))?;
    let profile = SeedProfile {
        root: root.clone(),
        config_file: xdg.config_file,
        sqlite_db: xdg.sqlite_db,
        avatar_dir: AvatarCache::default_dir().map_err(|e| format!("avatar dir: {e}"))?,
    };
    for path in [
        &profile.config_file,
        &profile.sqlite_db,
        &profile.avatar_dir,
    ] {
        if !path.starts_with(&root) {
            return Err(format!("path {} escapes the profile", path.display()));
        }
    }
    seed_in(&profile, &mut OsKeyringSecretStore, &assets, language)?;
    Ok(root)
}
