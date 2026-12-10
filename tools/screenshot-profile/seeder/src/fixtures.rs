//! Feste, fiktive Bezeichner und Kontakte des Screenshot-Profils.
//!
//! Alles ist erfunden: nur `example.com` / `example.org` und Nummern `+41 79 000 00 0x`.
//! Präfix `seed-`, damit nichts mit echten Keyring-Einträgen kollidieren könnte.

use xbabel_core::domain::AccountId;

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
    pub(crate) name: &'static str,
    pub(crate) email: &'static str,
    pub(crate) phone: &'static str,
    pub(crate) book: &'static str,
}

pub(crate) const CONTACTS: &[Contact] = &[
    Contact {
        slug: "anna",
        name: "Anna Beispiel",
        email: "anna.beispiel@example.com",
        phone: "+41 79 000 00 01",
        book: "work",
    },
    Contact {
        slug: "ben",
        name: "Ben Muster",
        email: "ben.muster@example.com",
        phone: "+41 79 000 00 02",
        book: "work",
    },
    Contact {
        slug: "clara",
        name: "Clara Exempel",
        email: "clara.exempel@example.com",
        phone: "+41 79 000 00 03",
        book: "work",
    },
    Contact {
        slug: "david",
        name: "David Probst",
        email: "david.probst@example.com",
        phone: "+41 79 000 00 04",
        book: "work",
    },
    Contact {
        slug: "eva",
        name: "Eva Fiktiv",
        email: "eva.fiktiv@example.org",
        phone: "+41 79 000 00 05",
        book: "home",
    },
    Contact {
        slug: "felix",
        name: "Felix Platzhalter",
        email: "felix.platzhalter@example.org",
        phone: "+41 79 000 00 06",
        book: "home",
    },
    Contact {
        slug: "greta",
        name: "Greta Muster",
        email: "greta.muster@example.org",
        phone: "+41 79 000 00 07",
        book: "home",
    },
];

pub(crate) fn account(id: &str) -> AccountId {
    AccountId(id.into())
}

pub(crate) fn contact_email(slug: &str) -> Option<String> {
    CONTACTS
        .iter()
        .find(|c| c.slug == slug)
        .map(|c| c.email.to_string())
}
