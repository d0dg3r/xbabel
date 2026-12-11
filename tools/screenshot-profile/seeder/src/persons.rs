//! **Person**s: vCards für den Fake-CardDAV, die lokale Speicherung aus dem Verzeichnis und
//! die Avatar-Silhouetten im Avatar-Cache.

use std::path::Path;
use std::time::SystemTime;

use xbabel_core::domain::ContextKind;
use xbabel_store::{AvatarCache, HubStore, LocalPersonRecord, SqliteHubStore};

use crate::fixtures::{CONTACTS, TEAMS, account};
use crate::language::{SeedLanguage, tr};

/// vCards für den Fake-CardDAV auf 127.0.0.1 (nur dort kommen Telefonnummern her).
pub(crate) fn write_vcards(dav_root: &Path, language: SeedLanguage) -> Result<(), String> {
    for contact in CONTACTS {
        let dir = dav_root.join("carddav").join(contact.book);
        std::fs::create_dir_all(&dir).map_err(|e| format!("dav dir: {e}"))?;
        let vcard = format!(
            "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:seed-{slug}\r\nFN:{name}\r\nEMAIL;TYPE=INTERNET:{email}\r\nTEL;TYPE=CELL:{phone}\r\nEND:VCARD\r\n",
            slug = contact.slug,
            name = contact.name.get(language),
            email = contact.email.get(language),
            phone = contact.phone,
        );
        std::fs::write(dir.join(format!("{}.vcf", contact.slug)), vcard)
            .map_err(|e| format!("write vcard: {e}"))?;
    }
    for cal in ["work", "home"] {
        std::fs::create_dir_all(dav_root.join("caldav").join(cal))
            .map_err(|e| format!("caldav dir: {e}"))?;
    }
    Ok(())
}

/// Hanna Demo (en: Holly Demo): eine lokale Speicherung aus dem Verzeichnis (nur Mail).
pub(crate) fn save_local_person(
    store: &mut SqliteHubStore,
    language: SeedLanguage,
) -> Result<(), String> {
    let name = tr("Hanna Demo", "Holly Demo");
    let email = tr("hanna.demo@example.com", "holly.demo@example.com");
    store
        .upsert_local_person(&LocalPersonRecord {
            display_name: name.get(language).into(),
            email: email.get(language).into(),
            context: ContextKind::Work,
            account_id: account(TEAMS),
        })
        .map_err(|e| format!("local person: {e}"))
}

/// Avatar-Bilder (fiktive Silhouetten aus `lib/make-avatars.sh`) in den Avatar-Cache des
/// Profils. David bleibt ohne Bild, damit das Monogramm zu sehen ist.
pub(crate) fn cache_avatars(
    avatar_dir: &Path,
    assets: &Path,
    language: SeedLanguage,
) -> Result<(), String> {
    let cache = AvatarCache::new(avatar_dir.to_path_buf());
    for contact in CONTACTS.iter().filter(|c| c.slug != "david") {
        let file = assets.join("avatars").join(format!("{}.png", contact.slug));
        let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let key = format!("person:email:{}", contact.email.get(language));
        cache
            .store(&key, &bytes, "image/png", SystemTime::now())
            .map_err(|e| format!("avatar: {e}"))?;
    }
    Ok(())
}
