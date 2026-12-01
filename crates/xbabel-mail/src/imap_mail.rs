//! Generic IMAP **MailSource** with a fake mailbox for tests.

use xbabel_core::{
    AccountId, MAIL_HISTORY_WINDOW_SECS, MailMessage, MailProvider, MailSourceConfig, ProviderError,
    SecretStore,
};

pub fn imap_secret_key(account_id: &AccountId, source_id: &str) -> String {
    format!("imap:{}:{}", account_id.0, source_id)
}

/// Minimal mailbox seam so tests never need a live IMAP server.
pub trait ImapMailbox {
    fn list_messages(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<MailMessage>, String>;
    fn fetch_body(&self, message_id: &str) -> Result<Option<String>, String>;
}

#[derive(Debug, Default, Clone)]
pub struct FakeImapMailbox {
    pub messages: Vec<MailMessage>,
    pub bodies: std::collections::HashMap<String, String>,
}

impl ImapMailbox for FakeImapMailbox {
    fn list_messages(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<MailMessage>, String> {
        Ok(self
            .messages
            .iter()
            .filter(|m| m.sent_at_epoch_secs >= from_epoch_secs && m.sent_at_epoch_secs <= to_epoch_secs)
            .cloned()
            .collect())
    }

    fn fetch_body(&self, message_id: &str) -> Result<Option<String>, String> {
        Ok(self.bodies.get(message_id).cloned())
    }
}

/// Parse comma-separated IMAP/RFC822 address lists into bare emails.
pub fn parse_imap_envelope_addrs(raw: &str) -> Vec<String> {
    crate::google::parse_address_header(raw)
}

pub struct ImapMailProvider<'a, M: ImapMailbox + ?Sized> {
    pub source: &'a MailSourceConfig,
    pub mailbox: &'a M,
}

impl<M: ImapMailbox + ?Sized> MailProvider for ImapMailProvider<'_, M> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_messages(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<MailMessage>, ProviderError> {
        let from = from_epoch_secs.max(to_epoch_secs.saturating_sub(MAIL_HISTORY_WINDOW_SECS));
        let mut messages = self
            .mailbox
            .list_messages(from, to_epoch_secs)
            .map_err(ProviderError::new)?;
        for message in &mut messages {
            message.source_id = self.source.id.clone();
            message.context = self.source.context;
        }
        Ok(messages)
    }

    fn fetch_body(&self, message_id: &str) -> Result<Option<String>, ProviderError> {
        self.mailbox
            .fetch_body(message_id)
            .map_err(ProviderError::new)
    }
}

/// Load IMAP password from the secret store (never from config.toml).
pub fn load_imap_password(
    secrets: &dyn SecretStore,
    account_id: &AccountId,
    source_id: &str,
) -> Result<Option<String>, ProviderError> {
    secrets
        .get_secret(&imap_secret_key(account_id, source_id))
        .map_err(|err| ProviderError::new(err.to_string()))
}
