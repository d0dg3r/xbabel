//! Connect a source onto an existing **Account** from its **Settings** card: which source
//! kinds the **Account** may connect, and creating the chosen one.

use super::google_grants::GrantedScopes;
use super::hub_sync::HubSyncStart;
use super::*;
use xbabel_calendar::google::{
    GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE, GOOGLE_GMAIL_READONLY_SCOPE,
};
use xbabel_core::{
    AddressBookSourceConfig, AddressBookSourceKind, MailSourceConfig, MailSourceKind,
};

/// A source kind an **Account** card can connect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceConnectKind {
    /// A Graph **MailSource** on a Teams Org **Account**, read with its Teams Graph token.
    OutlookMail,
    /// A Google People **AddressBookSource** on a Google **Account**. It needs the
    /// read-write contacts permission on the **Account**'s grant.
    GoogleContacts,
    /// A Gmail **MailSource** on a Google **Account**. It needs the Gmail read-only
    /// permission on the **Account**'s grant.
    Gmail,
}

/// What connecting a source kind on an **Account** takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceConnectStep {
    /// The **Account** already may read the source: `connect_account_source` creates it.
    CreateNow,
    /// Google must first grant these permissions in the browser.
    GoogleConsent(GoogleConsentRequest),
}

/// A Google browser consent for extra permissions, with the OAuth client of the grant.
/// `Debug` prints the client secret redacted.
#[derive(Clone, PartialEq, Eq)]
pub struct GoogleConsentRequest {
    pub client_id: String,
    pub client_secret: Option<String>,
    /// Exactly the permissions the source needs; Google keeps the ones already granted.
    pub scopes: Vec<String>,
}

impl std::fmt::Debug for GoogleConsentRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GoogleConsentRequest")
            .field("client_id", &self.client_id)
            .field(
                "client_secret",
                &self.client_secret.as_ref().map(|_| "<redacted>"),
            )
            .field("scopes", &self.scopes)
            .finish()
    }
}

/// What a finished Google browser consent granted. It stays in memory until the **Hub**
/// stores it in the **Account**'s grant in the keyring.
#[derive(Clone, PartialEq, Eq)]
pub struct GoogleConsentGrant {
    pub refresh_token: String,
    /// The permissions Google reported at the code exchange.
    pub scopes: Vec<String>,
    /// When the token exchange answered; the shell reads the clock, the **Hub** does not.
    pub granted_at_epoch_secs: i64,
}

impl std::fmt::Debug for GoogleConsentGrant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GoogleConsentGrant")
            .field("refresh_token", &"<redacted>")
            .field("scopes", &self.scopes)
            .field("granted_at_epoch_secs", &self.granted_at_epoch_secs)
            .finish()
    }
}

/// The Google permission a source kind needs; `None` for a kind that reads without one.
fn google_scope(kind: SourceConnectKind) -> Option<&'static str> {
    match kind {
        SourceConnectKind::OutlookMail => None,
        SourceConnectKind::GoogleContacts => Some(GOOGLE_CONTACTS_SCOPE),
        SourceConnectKind::Gmail => Some(GOOGLE_GMAIL_READONLY_SCOPE),
    }
}

impl HubController {
    /// The source kinds the **Account** may connect now: Outlook mail on a Teams Org
    /// **Account**, Google contacts and Gmail on a Google **Account** with a stored grant. A
    /// kind the **Account** already has is not offered again.
    pub fn source_connect_offers(&self, account_id: &AccountId) -> Vec<SourceConnectKind> {
        let teams_org =
            self.config.accounts.iter().any(|account| {
                &account.id == account_id && account.provider == ProviderKind::TeamsOrg
            });
        let google = self.known_google_grant(account_id).is_some();
        let mut offers = Vec::new();
        if teams_org && !self.has_mail_source(account_id, MailSourceKind::GraphMail) {
            offers.push(SourceConnectKind::OutlookMail);
        }
        if google && !self.has_address_book_source(account_id, AddressBookSourceKind::GooglePeople)
        {
            offers.push(SourceConnectKind::GoogleContacts);
        }
        if google && !self.has_mail_source(account_id, MailSourceKind::Gmail) {
            offers.push(SourceConnectKind::Gmail);
        }
        offers
    }

    fn has_mail_source(&self, account_id: &AccountId, kind: MailSourceKind) -> bool {
        self.config
            .mail_sources
            .iter()
            .any(|source| &source.account_id == account_id && source.kind == kind)
    }

    fn has_address_book_source(&self, account_id: &AccountId, kind: AddressBookSourceKind) -> bool {
        self.config
            .address_book_sources
            .iter()
            .any(|source| &source.account_id == account_id && source.kind == kind)
    }

    /// What connecting `kind` on the **Account** takes: create it now, or ask Google first
    /// for exactly the permission it needs. `None` when the **Account** cannot connect it.
    pub fn source_connect_step(
        &self,
        account_id: &AccountId,
        kind: SourceConnectKind,
    ) -> Option<SourceConnectStep> {
        let Some(scope) = google_scope(kind) else {
            return Some(SourceConnectStep::CreateNow);
        };
        let grant = self.known_google_grant(account_id)?;
        if grant.covers(scope) {
            return Some(SourceConnectStep::CreateNow);
        }
        Some(SourceConnectStep::GoogleConsent(GoogleConsentRequest {
            client_id: grant.client_id,
            client_secret: grant.client_secret,
            scopes: vec![scope.to_string()],
        }))
    }

    /// The permissions «Neu authentifizieren» asks Google for on this **Account**: the
    /// calendar, plus the permission of every Google source that still exists on it.
    pub fn settings_google_reauthentication_scopes(&self, account_id: &AccountId) -> Vec<String> {
        let mut scopes = vec![GOOGLE_CALENDAR_SCOPE.to_string()];
        if self.has_address_book_source(account_id, AddressBookSourceKind::GooglePeople) {
            scopes.push(GOOGLE_CONTACTS_SCOPE.to_string());
        }
        if self.has_mail_source(account_id, MailSourceKind::Gmail) {
            scopes.push(GOOGLE_GMAIL_READONLY_SCOPE.to_string());
        }
        scopes
    }

    /// Creates the source of `kind` on the **Account**: switched on, in the **Account**'s
    /// **Context**, under its fixed name. It reads with the **Account**'s own secret, so no
    /// secret is written. `None` when the **Account** does not offer `kind`, or when Google
    /// must first grant a permission (see [`HubController::source_connect_step`]).
    pub fn connect_account_source(
        &mut self,
        account_id: &AccountId,
        kind: SourceConnectKind,
    ) -> Result<Option<String>, StoreError> {
        if self.source_connect_step(account_id, kind) != Some(SourceConnectStep::CreateNow) {
            return Ok(None);
        }
        self.create_connected_source(account_id, kind)
    }

    /// The shell hands back the Google consent it ran for `kind`. On success the **Hub**
    /// creates the source. A cancelled or failed consent creates nothing.
    pub fn finish_source_connect_consent(
        &mut self,
        account_id: &AccountId,
        kind: SourceConnectKind,
        consent: Result<GoogleConsentGrant, String>,
    ) -> Result<Option<String>, StoreError> {
        let consent = consent.and_then(|granted| {
            let needed = google_scope(kind);
            if needed.is_some_and(|scope| !granted.scopes.iter().any(|got| got == scope)) {
                return Err(self.settings_google_permission_not_granted().to_string());
            }
            // The grant can vanish while the browser is open (a **HubBackup** import).
            let grant = self
                .known_google_grant(account_id)
                .ok_or_else(|| self.settings_google_grant_missing().to_string())?;
            Ok((granted, grant))
        });
        let (granted, grant) = match consent {
            Ok(consent) => consent,
            Err(err) => {
                let shown = self.settings_shown_message(&err);
                let line = self.settings_source_connect_failed(kind, &shown);
                self.source_connect_failures
                    .insert(account_id.clone(), line);
                return Ok(None);
            }
        };
        self.source_connect_failures.remove(account_id);
        self.record_google_grant(
            account_id,
            grant,
            granted.refresh_token,
            GrantedScopes::Added(&granted.scopes),
            granted.granted_at_epoch_secs,
        )?;
        self.create_connected_source(account_id, kind)
    }

    fn create_connected_source(
        &mut self,
        account_id: &AccountId,
        kind: SourceConnectKind,
    ) -> Result<Option<String>, StoreError> {
        if !self.source_connect_offers(account_id).contains(&kind) {
            return Ok(None);
        }
        let Some(context) = self
            .config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| account.context)
        else {
            return Ok(None);
        };
        let source_id = match kind {
            SourceConnectKind::OutlookMail => {
                let source_id = format!("src-graph-mail-{}", account_id.0);
                self.config.mail_sources.push(MailSourceConfig {
                    id: source_id.clone(),
                    account_id: account_id.clone(),
                    kind: MailSourceKind::GraphMail,
                    context,
                    name: self.settings_outlook_mail_source_name().to_string(),
                    enabled: true,
                    url: String::new(),
                    username: None,
                    imap_port: None,
                    invitation_calendar_id: None,
                    invitation_scan: None,
                    smtp_host: None,
                });
                source_id
            }
            SourceConnectKind::GoogleContacts => {
                let source_id = format!("src-google-people-{}", account_id.0);
                self.config
                    .address_book_sources
                    .push(AddressBookSourceConfig {
                        id: source_id.clone(),
                        account_id: account_id.clone(),
                        kind: AddressBookSourceKind::GooglePeople,
                        context,
                        name: self.settings_google_contacts_source_name().to_string(),
                        enabled: true,
                        url: String::new(),
                        username: None,
                    });
                source_id
            }
            SourceConnectKind::Gmail => {
                let source_id = format!("src-gmail-{}", account_id.0);
                self.config.mail_sources.push(MailSourceConfig {
                    id: source_id.clone(),
                    account_id: account_id.clone(),
                    kind: MailSourceKind::Gmail,
                    context,
                    name: self.settings_gmail_source_name().to_string(),
                    enabled: true,
                    url: String::new(),
                    username: None,
                    imap_port: None,
                    invitation_calendar_id: None,
                    invitation_scan: None,
                    smtp_host: None,
                });
                source_id
            }
        };
        self.persist_config()?;
        self.source_connect_failures.remove(account_id);
        self.connected_source_fetch.push(source_id.clone());
        Ok(Some(source_id))
    }

    /// The line on the **Account** card after connecting a source there failed.
    pub fn settings_source_connect_status(&self, account_id: &AccountId) -> Option<String> {
        self.source_connect_failures.get(account_id).cloned()
    }

    /// The sources connected since the last call, for one background fetch right away
    /// instead of the next sync. Taking it clears it.
    pub fn take_source_fetch(&mut self, now_epoch_secs: i64) -> Option<HubSyncStart> {
        let due = std::mem::take(&mut self.connected_source_fetch);
        let mail_sources: Vec<MailSourceConfig> = self
            .config
            .mail_sources
            .iter()
            .filter(|source| source.enabled && due.contains(&source.id))
            .cloned()
            .collect();
        let address_book_sources: Vec<AddressBookSourceConfig> = self
            .config
            .address_book_sources
            .iter()
            .filter(|source| source.enabled && due.contains(&source.id))
            .cloned()
            .collect();
        (!mail_sources.is_empty() || !address_book_sources.is_empty()).then(|| HubSyncStart {
            now_epoch_secs,
            calendar_sources: Vec::new(),
            address_book_sources,
            mail_sources,
            invitation_scans: Vec::new(),
        })
    }

    /// The line under an **AddressBookSource** in **Settings** after its last fetch failed.
    pub fn settings_address_book_source_status(&self, source_id: &str) -> Option<String> {
        let error = self
            .last_mail_sync_errors
            .iter()
            .find(|error| error.source_id == source_id)?;
        Some(self.settings_shown_message(&error.message))
    }

    /// The page that switches the Google API of this source on, while its last fetch failed
    /// because the API is switched off in the user's Google Cloud project.
    pub fn settings_source_activation_link(&self, source_id: &str) -> Option<String> {
        let error = self
            .last_mail_sync_errors
            .iter()
            .find(|error| error.source_id == source_id)?;
        xbabel_mail::google::GoogleApiDisabled::from_message(&error.message)
            .map(|disabled| disabled.activation_url)
    }

    /// Opens the activation page of this source via `opener`. `false` when the source has none.
    pub fn open_settings_source_activation(
        &self,
        source_id: &str,
        opener: &dyn xbabel_core::UrlOpener,
    ) -> Result<bool, ProviderError> {
        let Some(link) = self.settings_source_activation_link(source_id) else {
            return Ok(false);
        };
        opener.open_url(&link)?;
        Ok(true)
    }

    /// The line under a **MailSource** in **Settings** after its last fetch failed. A Graph
    /// **MailSource** without its Teams Graph token needs a Teams **Session**.
    pub fn settings_mail_source_status(&self, source_id: &str) -> Option<String> {
        let error = self
            .last_mail_sync_errors
            .iter()
            .find(|error| error.source_id == source_id)?;
        let graph_mail = self
            .config
            .mail_sources
            .iter()
            .any(|source| source.id == source_id && source.kind == MailSourceKind::GraphMail);
        if graph_mail && error.message == xbabel_mail::sync::MISSING_GRAPH_TOKEN {
            return Some(self.settings_teams_session_needed().to_string());
        }
        Some(self.settings_shown_message(&error.message))
    }
}

#[cfg(test)]
#[path = "source_connect_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "source_connect_google_tests.rs"]
mod google_tests;

#[cfg(test)]
#[path = "source_connect_gmail_tests.rs"]
mod gmail_tests;
