//! Address-book and mail sync for person-centric history (ADR-0007).

pub mod carddav;
pub mod graph;
pub mod google;
pub mod imap_mail;
pub mod sync;

pub use carddav::{
    CardDavAddressBookProvider, CardDavDirectory, FakeCardDavDirectory, LiveCardDavDirectory,
    carddav_secret_key, load_carddav_password, parse_vcard,
};
pub use graph::{
    GraphContactsProvider, GraphMailProvider, fetch_graph_contacts, fetch_graph_mail_messages,
    graph_mail_secret_key,
};
pub use google::{
    GoogleGmailProvider, GooglePeopleProvider, fetch_gmail_messages, fetch_google_people,
    gmail_secret_key, people_secret_key,
};
pub use imap_mail::{
    FakeImapMailbox, ImapMailProvider, ImapMailbox, LiveImapMailbox, imap_secret_key,
    parse_imap_envelope_addrs,
};
pub use sync::{
    MailSyncError, MailSyncReport, sync_address_book_sources, sync_carddav_with_fake,
    sync_mail_sources,
};
