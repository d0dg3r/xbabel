//! The **Invitation** scan of IMAP **MailSource**s: read new calendar parts of the INBOX, keep
//! the **Invitation**s whose event has not ended, write each `METHOD:REQUEST` into the
//! **MailSource**'s **InvitationCalendar** (new or updated) and remove the event of a `CANCEL`.
//! Network and secret store only; runs in the background. The **Hub** decides which scans run
//! and keeps the marks they return.

use xbabel_calendar::ics::{invitation_has_ended, parse_invitation};
use xbabel_calendar::invitation_write::{
    InvitationWrite, cancel_invitation_in_source, write_invitation_to_source,
};
use xbabel_core::{
    CalendarSourceConfig, InvitationMethod, InvitationScanMark, MailSourceConfig, SecretStore,
};

use crate::imap_calendar_parts::InvitationScanStart;
use crate::imap_mail::{ImapMailbox, LiveImapMailbox, load_imap_password};

/// One scan: an IMAP **MailSource**, its **InvitationCalendar**, the owner's address (the IMAP
/// login) and where the INBOX read starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationScan {
    pub mail_source: MailSourceConfig,
    pub calendar_source: CalendarSourceConfig,
    pub owner_address: String,
    pub start: InvitationScanStart,
}

/// What one scan did. `mark` is `None` when the INBOX read or a write failed: the next scan
/// then reads the same mail again (a repeated write leaves one event per UID).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationScanOutcome {
    pub mail_source_id: String,
    pub calendar_source_id: String,
    pub mark: Option<InvitationScanMark>,
    pub written: Vec<InvitationWrite>,
    pub errors: Vec<String>,
}

/// Runs every scan. `imap_mailbox` replaces the live IMAP server in tests.
pub fn run_invitation_scans(
    scans: &[InvitationScan],
    secrets: &dyn SecretStore,
    now_epoch_secs: i64,
    imap_mailbox: Option<&dyn ImapMailbox>,
) -> Vec<InvitationScanOutcome> {
    scans
        .iter()
        .map(|scan| run_invitation_scan(scan, secrets, now_epoch_secs, imap_mailbox))
        .collect()
}

fn run_invitation_scan(
    scan: &InvitationScan,
    secrets: &dyn SecretStore,
    now_epoch_secs: i64,
    imap_mailbox: Option<&dyn ImapMailbox>,
) -> InvitationScanOutcome {
    let mut outcome = InvitationScanOutcome {
        mail_source_id: scan.mail_source.id.clone(),
        calendar_source_id: scan.calendar_source.id.clone(),
        mark: None,
        written: Vec::new(),
        errors: Vec::new(),
    };
    let scanned = match imap_mailbox {
        Some(mailbox) => mailbox.scan_calendar_parts(&scan.start),
        None => live_mailbox(&scan.mail_source, secrets)
            .and_then(|live| live.scan_calendar_parts(&scan.start)),
    };
    let scanned = match scanned {
        Ok(scanned) => scanned,
        Err(err) => {
            outcome.errors.push(err);
            return outcome;
        }
    };
    for part in &scanned.parts {
        let Some(invitation) = parse_invitation(&part.calendar_text) else {
            continue;
        };
        // Only events that have not ended count; a series ends with its last occurrence.
        if invitation_has_ended(&invitation, now_epoch_secs) {
            continue;
        }
        let done = match invitation.method {
            InvitationMethod::Request => write_invitation_to_source(
                &scan.calendar_source,
                secrets,
                &invitation,
                &scan.owner_address,
            )
            .map(|written| outcome.written.push(written)),
            InvitationMethod::Cancel => {
                cancel_invitation_in_source(&scan.calendar_source, secrets, &invitation).map(|_| ())
            }
        };
        if let Err(err) = done {
            outcome.errors.push(err);
        }
    }
    // A failed write keeps the old mark: the next scan reads that mail again.
    if outcome.errors.is_empty() {
        outcome.mark = scanned.mark;
    }
    outcome
}

fn live_mailbox(
    source: &MailSourceConfig,
    secrets: &dyn SecretStore,
) -> Result<LiveImapMailbox, String> {
    let password = load_imap_password(secrets, &source.account_id, &source.id)
        .map_err(|err| err.message)?
        .ok_or_else(|| "missing IMAP password in secret store".to_string())?;
    LiveImapMailbox::from_source(source, &password)
}
