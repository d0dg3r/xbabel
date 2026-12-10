//! Feste, fiktive Bezeichner und Kontakte des Screenshot-Profils.
//!
//! Alles ist erfunden: nur `example.com` / `example.org` und Nummern `+41 79 000 00 0x`.
//! Präfix `seed-`, damit nichts mit echten Keyring-Einträgen kollidieren könnte.

use xbabel_core::domain::AccountId;

use crate::language::{SeedLanguage, Tr, tr};

pub(crate) const TEAMS: &str = "seed-teams-work";
pub(crate) const MATRIX: &str = "seed-matrix-home";
pub(crate) const CARDDAV_WORK: &str = "seed-carddav-work";
pub(crate) const CARDDAV_HOME: &str = "seed-carddav-home";
pub(crate) const CALDAV_WORK: &str = "seed-caldav-work";
pub(crate) const CALDAV_HOME: &str = "seed-caldav-home";
pub(crate) const ICS_HOME: &str = "seed-ics-home";
pub(crate) const SIP: &str = "seed-sip-work";
/// `lib/fake_dav.py` lauscht im Jail nur hier.
pub(crate) const DAV: &str = "http://127.0.0.1:8765";
pub(crate) const FAKE_SECRET: &str = "seed-only-not-a-real-secret";

pub(crate) struct Contact {
    pub(crate) slug: &'static str,
    pub(crate) name: Tr,
    pub(crate) email: Tr,
    pub(crate) phone: &'static str,
    pub(crate) book: &'static str,
}

const fn contact(
    slug: &'static str,
    name: Tr,
    email: Tr,
    phone: &'static str,
    book: &'static str,
) -> Contact {
    Contact {
        slug,
        name,
        email,
        phone,
        book,
    }
}

pub(crate) const CONTACTS: &[Contact] = &[
    contact(
        "anna",
        tr("Anna Beispiel", "Anna Example"),
        tr("anna.beispiel@example.com", "anna.example@example.com"),
        "+41 79 000 00 01",
        "work",
    ),
    contact(
        "ben",
        tr("Ben Muster", "Ben Sample"),
        tr("ben.muster@example.com", "ben.sample@example.com"),
        "+41 79 000 00 02",
        "work",
    ),
    contact(
        "clara",
        tr("Clara Exempel", "Clara Specimen"),
        tr("clara.exempel@example.com", "clara.specimen@example.com"),
        "+41 79 000 00 03",
        "work",
    ),
    contact(
        "david",
        tr("David Probst", "David Draft"),
        tr("david.probst@example.com", "david.draft@example.com"),
        "+41 79 000 00 04",
        "work",
    ),
    contact(
        "eva",
        tr("Eva Fiktiv", "Eva Fiction"),
        tr("eva.fiktiv@example.org", "eva.fiction@example.org"),
        "+41 79 000 00 05",
        "home",
    ),
    contact(
        "felix",
        tr("Felix Platzhalter", "Felix Placeholder"),
        tr(
            "felix.platzhalter@example.org",
            "felix.placeholder@example.org",
        ),
        "+41 79 000 00 06",
        "home",
    ),
    contact(
        "greta",
        tr("Greta Muster", "Greta Sample"),
        tr("greta.muster@example.org", "greta.sample@example.org"),
        "+41 79 000 00 07",
        "home",
    ),
];

pub(crate) fn account(id: &str) -> AccountId {
    AccountId(id.into())
}

fn find(slug: &str) -> Option<&'static Contact> {
    CONTACTS.iter().find(|c| c.slug == slug)
}

pub(crate) fn contact_email(slug: &str, language: SeedLanguage) -> Option<String> {
    find(slug).map(|c| c.email.get(language).to_string())
}

/// Der Anzeigename eines Kontakts (`anna` → «Anna Beispiel» / «Anna Example»).
pub(crate) fn contact_name(slug: &str, language: SeedLanguage) -> &'static str {
    find(slug).expect("seed contact slug").name.get(language)
}
