//! Orchestrate address-book and mail sync into a **PersonMailIndex** / cache.
//!
//! A sync is a fetch (network and secret store, no index; runs in the background) and an
//! ingest into the index (runs where the index lives).

use std::collections::HashSet;

use xbabel_core::{
    AddressBookEntry, AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind,
    MAIL_HISTORY_WINDOW_SECS, MailMessage, MailProvider, MailSourceConfig, MailSourceKind,
    PersonMailCache, PersonMailIndex, ProviderError, SecretStore,
};

use xbabel_calendar::google::{GoogleOAuthSecret, refresh_access_token};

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

/// What a Graph fetch reports when the keyring holds no Teams Graph token.
pub const MISSING_GRAPH_TOKEN: &str = "missing Graph access token";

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

/// The access token for a Google source. The key holds the **Account**'s Google grant,
/// which is exchanged for a fresh access token; a bare token (fixtures) is used as is.
fn google_token_from_secret(
    secrets: &dyn SecretStore,
    key: &str,
) -> Result<Option<String>, ProviderError> {
    let Some(stored) = token_from_secret(secrets, key)? else {
        return Ok(None);
    };
    match serde_json::from_str::<GoogleOAuthSecret>(&stored) {
        Ok(grant) => refresh_access_token(&grant)
            .map(|tokens| Some(tokens.access_token))
            .map_err(ProviderError::new),
        Err(_) => Ok(Some(stored)),
    }
}

/// What one **AddressBookSource** returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedAddressBook {
    pub source_id: String,
    pub entries: Vec<AddressBookEntry>,
}

/// What one **MailSource** returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedMailbox {
    pub source_id: String,
    pub messages: Vec<MailMessage>,
}

/// The fetch half of a mail sync. It never touches a **PersonMailIndex**, so it runs in the
/// background; the ingest writes it into the index on the UI side.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FetchedPersonMail {
    pub address_books: Vec<FetchedAddressBook>,
    pub mailboxes: Vec<FetchedMailbox>,
    pub errors: Vec<MailSyncError>,
}

/// Fetch every enabled **AddressBookSource** and **MailSource**. Fakes replace the live
/// CardDAV directory and IMAP mailbox in tests.
pub fn fetch_person_mail(
    address_book_sources: &[AddressBookSourceConfig],
    mail_sources: &[MailSourceConfig],
    secrets: &dyn SecretStore,
    now_epoch_secs: i64,
    carddav_directory: Option<&dyn CardDavDirectory>,
    imap_mailbox: Option<&dyn ImapMailbox>,
) -> FetchedPersonMail {
    let mut fetched = FetchedPersonMail::default();
    for source in address_book_sources.iter().filter(|s| s.enabled) {
        match fetch_address_book(source, secrets, carddav_directory) {
            Ok(entries) => fetched.address_books.push(FetchedAddressBook {
                source_id: source.id.clone(),
                entries,
            }),
            Err(err) => fetched.errors.push(MailSyncError {
                source_id: source.id.clone(),
                source_name: source.name.clone(),
                message: err.message,
            }),
        }
    }
    for source in mail_sources.iter().filter(|s| s.enabled) {
        match fetch_mailbox(source, secrets, now_epoch_secs, imap_mailbox) {
            Ok(messages) => fetched.mailboxes.push(FetchedMailbox {
                source_id: source.id.clone(),
                messages,
            }),
            Err(err) => fetched.errors.push(MailSyncError {
                source_id: source.id.clone(),
                source_name: source.name.clone(),
                message: err.message,
            }),
        }
    }
    fetched
}

/// Fetch one **AddressBookSource**. Network and secret store only; no index.
fn fetch_address_book(
    source: &AddressBookSourceConfig,
    secrets: &dyn SecretStore,
    carddav_directory: Option<&dyn CardDavDirectory>,
) -> Result<Vec<AddressBookEntry>, ProviderError> {
    match source.kind {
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
                Ok(None) => Err(ProviderError::new(MISSING_GRAPH_TOKEN)),
                Err(err) => Err(err),
            }
        }
        AddressBookSourceKind::GooglePeople => {
            let key = gmail_secret_key(&source.account_id);
            match google_token_from_secret(secrets, &key) {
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
    }
}

/// Fetch one **MailSource** inside the mail history window. Network and secret store only.
fn fetch_mailbox(
    source: &MailSourceConfig,
    secrets: &dyn SecretStore,
    now_epoch_secs: i64,
    imap_mailbox: Option<&dyn ImapMailbox>,
) -> Result<Vec<MailMessage>, ProviderError> {
    let from = now_epoch_secs.saturating_sub(MAIL_HISTORY_WINDOW_SECS);
    match source.kind {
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
                Ok(None) => Err(ProviderError::new(MISSING_GRAPH_TOKEN)),
                Err(err) => Err(err),
            }
        }
        MailSourceKind::Gmail => {
            let key = gmail_secret_key(&source.account_id);
            match google_token_from_secret(secrets, &key) {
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
        MailSourceKind::Imap => match load_imap_password(secrets, &source.account_id, &source.id) {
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
        },
    }
}

/// The ingest half of a mail sync. Results and errors of a source id outside `live_source_ids`
/// are dropped: that **AddressBookSource** or **MailSource** was removed or switched off while
/// its fetch ran.
pub fn ingest_person_mail(
    fetched: FetchedPersonMail,
    live_source_ids: &HashSet<String>,
    index: &mut PersonMailIndex,
    cache: &mut dyn PersonMailCache,
) -> MailSyncReport {
    let mut report = MailSyncReport {
        errors: fetched
            .errors
            .into_iter()
            .filter(|error| live_source_ids.contains(&error.source_id))
            .collect(),
        ..MailSyncReport::default()
    };

    let mut all_entries = Vec::new();
    for book in fetched.address_books {
        if live_source_ids.contains(&book.source_id) {
            report.synced_address_books += 1;
            all_entries.extend(book.entries);
        }
    }
    if report.synced_address_books > 0 {
        index.ingest_address_book(all_entries);
        for person in index.people() {
            if cache.upsert_person(person).is_ok() {
                report.upserted_people += 1;
            }
        }
    }

    let mut all_messages = Vec::new();
    for mailbox in fetched.mailboxes {
        if live_source_ids.contains(&mailbox.source_id) {
            report.synced_mailboxes += 1;
            all_messages.extend(mailbox.messages);
        }
    }
    if !all_messages.is_empty() {
        // Messages merge by id, so a failed source keeps what the index already holds.
        index.ingest_mail(all_messages.clone());
        for message in &all_messages {
            if cache.upsert_mail_message(message).is_ok() {
                report.upserted_messages += 1;
            }
        }
    }

    report
}

/// Ids of the enabled **AddressBookSource**s and **MailSource**s: the live set that
/// `ingest_person_mail` keeps. A source removed or switched off while its fetch ran is not
/// in it.
pub fn live_source_ids(
    address_book_sources: &[AddressBookSourceConfig],
    mail_sources: &[MailSourceConfig],
) -> HashSet<String> {
    let books = address_book_sources
        .iter()
        .filter(|source| source.enabled)
        .map(|source| source.id.clone());
    let mailboxes = mail_sources
        .iter()
        .filter(|source| source.enabled)
        .map(|source| source.id.clone());
    books.chain(mailboxes).collect()
}

pub fn sync_address_book_sources(
    sources: &[AddressBookSourceConfig],
    secrets: &dyn SecretStore,
    index: &mut PersonMailIndex,
    cache: &mut dyn PersonMailCache,
    carddav_directory: Option<&dyn CardDavDirectory>,
) -> MailSyncReport {
    let fetched = fetch_person_mail(sources, &[], secrets, 0, carddav_directory, None);
    let live = live_source_ids(sources, &[]);
    ingest_person_mail(fetched, &live, index, cache)
}

pub fn sync_mail_sources(
    sources: &[MailSourceConfig],
    secrets: &dyn SecretStore,
    index: &mut PersonMailIndex,
    cache: &mut dyn PersonMailCache,
    now_epoch_secs: i64,
    imap_mailbox: Option<&dyn ImapMailbox>,
) -> MailSyncReport {
    let fetched = fetch_person_mail(&[], sources, secrets, now_epoch_secs, None, imap_mailbox);
    let live = live_source_ids(&[], sources);
    ingest_person_mail(fetched, &live, index, cache)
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
