//! Der Seeder darf nur im Jail laufen (`lib/jail.sh`): sonst träfe er das echte Profil und
//! den echten Keyring. Die Prüfung liest die Umgebung über `env`, damit sie testbar ist.

use std::path::{Path, PathBuf};

/// Gibt `SEED_PROFILE_ROOT` zurück, wenn die XDG-Verzeichnisse darin liegen und der
/// Session-Bus privat ist; sonst eine Fehlermeldung.
pub fn guard_isolation(env: impl Fn(&str) -> Option<String>) -> Result<PathBuf, String> {
    let root = env("SEED_PROFILE_ROOT")
        .map(PathBuf::from)
        .ok_or("SEED_PROFILE_ROOT unset: run via reseed.sh")?;
    for var in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"] {
        let value = env(var).unwrap_or_default();
        if value.is_empty() || !Path::new(&value).starts_with(&root) {
            return Err(format!("{var} is not inside the profile"));
        }
    }
    // Der echte Bus (und damit der echte Keyring) liegt unter /run/user/<uid>.
    let bus = env("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
    if bus.is_empty() || bus.contains("/run/user/") {
        return Err("not on the private session bus".into());
    }
    Ok(root)
}
