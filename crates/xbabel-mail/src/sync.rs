//! Orchestrate address-book and mail sync into a **PersonMailIndex** / cache.

use xbabel_core::{
    AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, MAIL_HISTORY_WINDOW_SECS,
    MailProvider, MailSourceConfig, MailSourceKind, PersonMailCache, PersonMailIndex,
    ProviderError, SecretStore,
};

use crate::carddav::{
    CardDavAddressBookProvider, CardDavDirectory, FakeCardDavDirectory, LiveCardDavDirectory,
    load_carddav_password,
};
use crate::google::{
    GMAIL_API_BASE, GoogleGmailProvider, GooglePeopleProvider, PEOPLE_API_BASE, gmail_secret_key,
};
use crate::graph::{
    GRAPH_API_BASE, GraphContactsProvider, GraphMailProvider, graph_mail_secret_key,
};
use crate::imap_mail::{
    FakeImapMailbox, ImapMailProvider, ImapMailbox, LiveImapMailbox, load_imap_password,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailSyncError {
    pub source_id: String,
    pub source_name: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MailSyncReport {
    pub synced_address_books: usize,
    pub synced_mailboxes: usize,
    pub upserted_people: usize,
    pub upserted_messages: usize,
    pub errors: Vec<MailSyncError>,
}

fn token_from_secret(
    secrets: &dyn SecretStore,
    key: &str,
) -> Result<Option<String>, ProviderError> {
    match secrets.get_secret(key) {
        Ok(value) => Ok(value),
        Err(err) => Err(ProviderError::new(err.to_string())),
    }
}

pub fn sync_address_book_sources(
    sources: &[AddressBookSourceConfig],
    secrets: &dyn SecretStore,
    index: &mut PersonMailIndex,
    cache: &mut dyn PersonMailCache,
    carddav_directory: Option<&dyn CardDavDirectory>,
) -> MailSyncReport {
    let mut report = MailSyncReport::default();
    let mut all_entries = Vec::new();

    for source in sources.iter().filter(|s| s.enabled) {
        let result = match source.kind {
            AddressBookSourceKind::GraphContacts => {
                let key = graph_mail_secret_key(&source.account_id);
                match token_from_secret(secrets, &key) {
                    Ok(Some(token)) => {
                        let api_base = if source.url.is_empty() {
                            GRAPH_API_BASE
                        } else {
                            source.url.as_str()
                        };
                        let provider = GraphContactsProvider {
                            source,
                            access_token: &token,
                            api_base,
                        };
                        provider.list_entries()
                    }
                    Ok(None) => Err(ProviderError::new("missing Graph access token")),
                    Err(err) => Err(err),
                }
            }
            AddressBookSourceKind::GooglePeople => {
                let key = gmail_secret_key(&source.account_id);
                match token_from_secret(secrets, &key) {
                    Ok(Some(token)) => {
                        let api_base = if source.url.is_empty() {
                            PEOPLE_API_BASE
                        } else {
                            source.url.as_str()
                        };
                        let provider = GooglePeopleProvider {
                            source,
                            access_token: &token,
                            api_base,
                        };
                        provider.list_entries()
                    }
                    Ok(None) => Err(ProviderError::new("missing Google access token")),
                    Err(err) => Err(err),
                }
            }
            AddressBookSourceKind::CardDav => {
                match load_carddav_password(secrets, &source.account_id, &source.id) {
                    Ok(None) => Err(ProviderError::new(
                        "missing CardDAV password in secret store",
                    )),
                    Ok(Some(password)) => {
                        if let Some(directory) = carddav_directory {
                            let provider = CardDavAddressBookProvider { source, directory };
                            provider.list_entries()
                        } else {
                            match LiveCardDavDirectory::from_source(source, &password) {
                                Ok(live) => {
                                    let provider = CardDavAddressBookProvider {
                                        source,
                                        directory: &live,
                                    };
                                    provider.list_entries()
                                }
                                Err(err) => Err(ProviderError::new(err)),
                            }
                        }
                    }
                    Err(err) => Err(err),
                }
            }
        };

        match result {
            Ok(entries) => {
                report.synced_address_books += 1;
                all_entries.extend(entries);
            }
            Err(err) => report.errors.push(MailSyncError {
                source_id: source.id.clone(),
                source_name: source.name.clone(),
                message: err.message,
            }),
        }
    }

    if !all_entries.is_empty() || report.synced_address_books > 0 {
        index.ingest_address_book(all_entries);
        for person in index.people() {
            if cache.upsert_person(person).is_ok() {
                report.upserted_people += 1;
            }
        }
    }

    report
}

pub fn sync_mail_sources(
    sources: &[MailSourceConfig],
    secrets: &dyn SecretStore,
    index: &mut PersonMailIndex,
    cache: &mut dyn PersonMailCache,
    now_epoch_secs: i64,
    imap_mailbox: Option<&dyn ImapMailbox>,
) -> MailSyncReport {
    let mut report = MailSyncReport::default();
    let from = now_epoch_secs.saturating_sub(MAIL_HISTORY_WINDOW_SECS);
    let mut all_messages = Vec::new();

    for source in sources.iter().filter(|s| s.enabled) {
        let result = match source.kind {
            MailSourceKind::GraphMail => {
                let key = graph_mail_secret_key(&source.account_id);
                match token_from_secret(secrets, &key) {
                    Ok(Some(token)) => {
                        let api_base = if source.url.is_empty() {
                            GRAPH_API_BASE
                        } else {
                            source.url.as_str()
                        };
                        let provider = GraphMailProvider {
                            source,
                            access_token: &token,
                            api_base,
                        };
                        provider.list_messages(from, now_epoch_secs)
                    }
                    Ok(None) => Err(ProviderError::new("missing Graph access token")),
                    Err(err) => Err(err),
                }
            }
            MailSourceKind::Gmail => {
                let key = gmail_secret_key(&source.account_id);
                match token_from_secret(secrets, &key) {
                    Ok(Some(token)) => {
                        let api_base = if source.url.is_empty() {
                            GMAIL_API_BASE
                        } else {
                            source.url.as_str()
                        };
                        let provider = GoogleGmailProvider {
                            source,
                            access_token: &token,
                            api_base,
                        };
                        provider.list_messages(from, now_epoch_secs)
                    }
                    Ok(None) => Err(ProviderError::new("missing Google access token")),
                    Err(err) => Err(err),
                }
            }
            MailSourceKind::Imap => {
                match load_imap_password(secrets, &source.account_id, &source.id) {
                    Ok(None) => Err(ProviderError::new("missing IMAP password in secret store")),
                    Ok(Some(password)) => {
                        if let Some(mailbox) = imap_mailbox {
                            let provider = ImapMailProvider { source, mailbox };
                            provider.list_messages(from, now_epoch_secs)
                        } else {
                            match LiveImapMailbox::from_source(source, &password) {
                                Ok(live) => {
                                    let provider = ImapMailProvider {
                                        source,
                                        mailbox: &live,
                                    };
                                    provider.list_messages(from, now_epoch_secs)
                                }
                                Err(err) => Err(ProviderError::new(err)),
                            }
                        }
                    }
                    Err(err) => Err(err),
                }
            }
        };

        match result {
            Ok(messages) => {
                report.synced_mailboxes += 1;
                all_messages.extend(messages);
            }
            Err(err) => report.errors.push(MailSyncError {
                source_id: source.id.clone(),
                source_name: source.name.clone(),
                message: err.message,
            }),
        }
    }

    if !all_messages.is_empty() {
        // Preserve previously cached messages on partial failure by merging ids.
        index.ingest_mail(all_messages.clone());
        for message in &all_messages {
            if cache.upsert_mail_message(message).is_ok() {
                report.upserted_messages += 1;
            }
        }
    }

    report
}

/// Convenience for unit tests that only have a fake IMAP mailbox.
pub fn sync_imap_with_fake(
    source: &MailSourceConfig,
    secrets: &dyn SecretStore,
    fake: &FakeImapMailbox,
    index: &mut PersonMailIndex,
    cache: &mut dyn PersonMailCache,
    now_epoch_secs: i64,
) -> MailSyncReport {
    sync_mail_sources(
        std::slice::from_ref(source),
        secrets,
        index,
        cache,
        now_epoch_secs,
        Some(fake),
    )
}

/// Convenience for unit tests that only have a fake CardDAV directory.
pub fn sync_carddav_with_fake(
    source: &AddressBookSourceConfig,
    secrets: &dyn SecretStore,
    fake: &FakeCardDavDirectory,
    index: &mut PersonMailIndex,
    cache: &mut dyn PersonMailCache,
) -> MailSyncReport {
    sync_address_book_sources(
        std::slice::from_ref(source),
        secrets,
        index,
        cache,
        Some(fake),
    )
}
