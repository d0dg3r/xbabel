//! Address-book and mail sync for person-centric history (ADR-0007).

pub mod carddav;
pub mod google;
pub mod graph;
pub mod imap_calendar_parts;
pub mod imap_mail;
pub mod invitation_mime;
pub mod invitations;
pub mod reply_mail;
pub mod reply_sender;
pub mod smtp_reply;
pub mod sync;

pub use carddav::{
    CardDavAddressBookProvider, CardDavDirectory, FakeCardDavDirectory, LiveCardDavDirectory,
    carddav_secret_key, load_carddav_password, parse_vcard,
};
pub use google::{
    GoogleGmailProvider, GooglePeopleProvider, fetch_gmail_messages, fetch_google_people,
    gmail_secret_key, people_secret_key,
};
pub use graph::{
    GraphContactsProvider, GraphMailProvider, GraphPhotoBytes, GraphPhotoTarget,
    fetch_graph_contacts, fetch_graph_mail_messages, fetch_graph_person_photo_bytes,
    fetch_remote_photo_bytes, graph_mail_secret_key, load_graph_person_photo_into_cache,
};
pub use imap_calendar_parts::{
    CalendarPart, InvitationScanStart, ScannedCalendarParts, scan_calendar_parts,
};
pub use imap_mail::{
    FAKE_UID_VALIDITY, FakeCalendarMail, FakeImapMailbox, ImapMailProvider, ImapMailbox,
    LiveImapMailbox, imap_secret_key, parse_imap_envelope_addrs,
};
pub use invitation_mime::calendar_text_from_mime;
pub use invitations::{InvitationScan, InvitationScanOutcome, run_invitation_scans};
pub use reply_mail::{MimeStamp, ReplyMail, reply_mime};
pub use reply_sender::{
    FakeReplySender, InvitationReply, InvitationReplySender, LiveSmtpSender, SUBMISSION_PORT,
    SentReply,
};
pub use smtp_reply::{SmtpLogin, SmtpServer, send_reply_mail};
pub use sync::{
    FetchedAddressBook, FetchedMailbox, FetchedPersonMail, MailSyncError, MailSyncReport,
    fetch_person_mail, ingest_person_mail, live_source_ids, sync_address_book_sources,
    sync_carddav_with_fake, sync_mail_sources,
};
