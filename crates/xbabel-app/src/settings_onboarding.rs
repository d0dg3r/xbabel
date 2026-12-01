//! Settings onboarding copy (testable without GPUI).

/// Hint shown when adding a Nextcloud Talk **Account** in Settings.
pub const TALK_ONBOARDING_HINT: &str = "Nextcloud Talk (ADR-0012): Basis-URL + Benutzername + App-Passwort (nicht Login-Passwort) nur im Keyring. App-Passwort unter Sicherheit → Geräte & Sitzungen in der Nextcloud-Weboberfläche erstellen.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn talk_onboarding_hint_documents_app_password_path() {
        assert!(TALK_ONBOARDING_HINT.contains("App-Passwort"));
        assert!(TALK_ONBOARDING_HINT.contains("nicht Login-Passwort"));
        assert!(TALK_ONBOARDING_HINT.contains("Geräte & Sitzungen"));
    }
}