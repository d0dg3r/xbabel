//! Sprache des Seeds: `de` (Default, der bisherige Seed) oder `en` (README-Bilder).
//! Jeder sichtbare Text des Seeds steht als [`Tr`]-Paar neben seinem Fixture.

/// Die Sprache der geseedeten Inhalte. Bezeichner, Zeitzone und Nummern bleiben gleich.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeedLanguage {
    #[default]
    De,
    En,
}

impl SeedLanguage {
    /// Das Sprach-Argument von `reseed.sh` / des Seeders; ohne Argument der deutsche Seed.
    pub fn from_arg(arg: Option<&str>) -> Result<Self, String> {
        match arg {
            None | Some("de") => Ok(Self::De),
            Some("en") => Ok(Self::En),
            Some(other) => Err(format!("unknown seed language {other:?} (use de or en)")),
        }
    }
}

/// Ein Text des Seeds auf Deutsch und Englisch.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tr {
    pub(crate) de: &'static str,
    pub(crate) en: &'static str,
}

/// `tr("Deutsch", "English")`.
pub(crate) const fn tr(de: &'static str, en: &'static str) -> Tr {
    Tr { de, en }
}

impl Tr {
    pub(crate) fn get(self, language: SeedLanguage) -> &'static str {
        match language {
            SeedLanguage::De => self.de,
            SeedLanguage::En => self.en,
        }
    }
}
