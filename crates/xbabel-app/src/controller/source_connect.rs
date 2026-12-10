//! Connect a source onto an existing **Account** from its **Settings** card: which source
//! kinds the **Account** may connect, and creating the chosen one.

use super::hub_sync::HubSyncStart;
use super::*;
use xbabel_core::{MailSourceConfig, MailSourceKind};

/// A source kind an **Account** card can connect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceConnectKind {
    /// A Graph **MailSource** on a Teams Org **Account**, read with its Teams Graph token.
    OutlookMail,
}

impl HubController {
    /// The source kinds the **Account** may connect now.
    pub fn source_connect_offers(&self, account_id: &AccountId) -> Vec<SourceConnectKind> {
        let teams_org =
            self.config.accounts.iter().any(|account| {
                &account.id == account_id && account.provider == ProviderKind::TeamsOrg
            });
        let has_graph_mail = self.config.mail_sources.iter().any(|source| {
            &source.account_id == account_id && source.kind == MailSourceKind::GraphMail
        });
        if teams_org && !has_graph_mail {
            vec![SourceConnectKind::OutlookMail]
        } else {
            Vec::new()
        }
    }

    /// Creates the source of `kind` on the **Account**: switched on, in the **Account**'s
    /// **Context**, under its fixed name. It reads with the **Account**'s own secret, so no
    /// secret is written. `None` when the **Account** does not offer `kind`.
    pub fn connect_account_source(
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
        });
        self.persist_config()?;
        self.connected_source_fetch.push(source_id.clone());
        Ok(Some(source_id))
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
        (!mail_sources.is_empty()).then(|| HubSyncStart {
            now_epoch_secs,
            calendar_sources: Vec::new(),
            address_book_sources: Vec::new(),
            mail_sources,
        })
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
        if graph_mail && error.message == MISSING_GRAPH_TOKEN {
            return Some(self.settings_teams_session_needed().to_string());
        }
        Some(self.settings_shown_message(&error.message))
    }
}

/// What the Graph mail fetch reports when the keyring holds no Teams Graph token.
const MISSING_GRAPH_TOKEN: &str = "missing Graph access token";

#[cfg(test)]
#[path = "source_connect_tests.rs"]
mod tests;
