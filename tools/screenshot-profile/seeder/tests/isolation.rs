//! Der Seeder läuft nur im Jail: XDG-Verzeichnisse im Profil, privater Session-Bus.

use std::collections::HashMap;
use std::path::PathBuf;

use xbabel_screenshot_seeder::guard_isolation;

/// Die Umgebung, die `lib/jail.sh` dem Seeder gibt.
fn jail_env() -> HashMap<&'static str, String> {
    HashMap::from([
        (
            "SEED_PROFILE_ROOT",
            "/repo/tools/screenshot-profile/profile".into(),
        ),
        (
            "XDG_CONFIG_HOME",
            "/repo/tools/screenshot-profile/profile/config".into(),
        ),
        (
            "XDG_DATA_HOME",
            "/repo/tools/screenshot-profile/profile/data".into(),
        ),
        (
            "XDG_CACHE_HOME",
            "/repo/tools/screenshot-profile/profile/cache".into(),
        ),
        (
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/tmp/dbus-SEED,guid=0".into(),
        ),
    ])
}

fn guard(env: &HashMap<&'static str, String>) -> Result<PathBuf, String> {
    guard_isolation(|name| env.get(name).cloned())
}

#[test]
fn guard_refuses_a_data_dir_outside_the_profile() {
    let mut env = jail_env();
    env.insert("XDG_DATA_HOME", "/home/someone/.local/share".into());
    assert!(guard(&env).is_err());
}

#[test]
fn guard_refuses_the_real_session_bus() {
    let mut env = jail_env();
    env.insert(
        "DBUS_SESSION_BUS_ADDRESS",
        "unix:path=/run/user/1000/bus".into(),
    );
    assert!(guard(&env).is_err());
}

#[test]
fn guard_accepts_the_jail_and_returns_the_profile_root() {
    assert_eq!(
        guard(&jail_env()),
        Ok(PathBuf::from("/repo/tools/screenshot-profile/profile"))
    );
}
