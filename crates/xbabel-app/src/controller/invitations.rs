//! **Invitation**s of IMAP **MailSource**s: the **InvitationCalendar** assignment, the scans a
//! sync starts, and the marks their outcomes leave. The scans themselves run in the background
//! (`xbabel_mail::run_invitation_scans`); nothing here touches the network.

use super::*;
use xbabel_core::MailSourceKind;
use xbabel_mail::{InvitationScan, InvitationScanOutcome, InvitationScanStart};

/// The first scan after an assignment reads the INBOX this far back.
const FIRST_SCAN_SECS: i64 = 30 * 86_400;

impl HubController {
    /// Assigns the **InvitationCalendar** of an IMAP **MailSource** (`None` turns it off). Only a
    /// writable CalDAV or Google **CalendarSource** can be one.
    pub fn set_mail_invitation_calendar(
        &mut self,
        mail_source_id: &str,
        calendar_source_id: Option<String>,
    ) -> Result<(), StoreError> {
        if let Some(id) = calendar_source_id.as_deref() {
            let calendar = self
                .config
                .calendar_sources
                .iter()
                .find(|source| source.id == id)
                .ok_or_else(|| StoreError::new(self.settings_unknown_source(id)))?;
            if !is_invitation_calendar(calendar) {
                return Err(StoreError::new(
                    self.settings_invitation_calendar_not_eligible(),
                ));
            }
        }
        let unknown = self.settings_unknown_source(mail_source_id);
        let source = self
            .config
            .mail_sources
            .iter_mut()
            .find(|source| source.id == mail_source_id && source.kind == MailSourceKind::Imap)
            .ok_or_else(|| StoreError::new(unknown))?;
        // Another assignment starts over: its first scan searches the last 30 days.
        if source.invitation_calendar_id != calendar_source_id {
            source.invitation_scan = None;
        }
        source.invitation_calendar_id = calendar_source_id;
        self.persist_config()
    }

    /// One scan per switched-on IMAP **MailSource** whose **InvitationCalendar** still exists.
    pub(crate) fn invitation_scans(&self, now_epoch_secs: i64) -> Vec<InvitationScan> {
        self.config
            .mail_sources
            .iter()
            .filter(|source| source.enabled && source.kind == MailSourceKind::Imap)
            .filter_map(|source| {
                let calendar_id = source.invitation_calendar_id.as_deref()?;
                let calendar = self.config.calendar_sources.iter().find(|calendar| {
                    calendar.id == calendar_id && is_invitation_calendar(calendar)
                })?;
                Some(InvitationScan {
                    mail_source: source.clone(),
                    calendar_source: calendar.clone(),
                    owner_address: source.username.clone().unwrap_or_default(),
                    start: InvitationScanStart {
                        since_epoch_secs: now_epoch_secs - FIRST_SCAN_SECS,
                        mark: source.invitation_scan,
                    },
                })
            })
            .collect()
    }

    /// The scans landed: each keeps its mark, so the next sync reads only newer mail. A mark for
    /// an **InvitationCalendar** that changed meanwhile is dropped. A failed scan shows on its
    /// **MailSource** row until the next mail sync.
    pub fn apply_invitation_scans(&mut self, outcomes: Vec<InvitationScanOutcome>) {
        let mut marked = false;
        for outcome in &outcomes {
            let Some(mark) = outcome.mark else {
                continue;
            };
            if let Some(source) = self.config.mail_sources.iter_mut().find(|source| {
                source.id == outcome.mail_source_id
                    && source.invitation_calendar_id.as_deref()
                        == Some(outcome.calendar_source_id.as_str())
            }) {
                source.invitation_scan = Some(mark);
                marked = true;
            }
        }
        if marked && self.persist_config().is_err() {
            // The marks stay in memory; the next save writes them.
            xbabel_core::diagnostics::record(xbabel_core::diagnostics::DiagnosticEvent {
                level: xbabel_core::diagnostics::DiagnosticLevel::Warn,
                subsystem: "mail",
                message: "Invitation scan mark not saved".to_string(),
                provider: None,
                account: None,
                code: Some("invitation_scan_mark_not_saved".to_string()),
                host: None,
            });
        }
        for outcome in outcomes {
            let Some(source) = self
                .config
                .mail_sources
                .iter()
                .find(|source| source.id == outcome.mail_source_id)
            else {
                continue;
            };
            let source_name = source.name.clone();
            for message in outcome.errors {
                self.last_mail_sync_errors.push(xbabel_mail::MailSyncError {
                    source_id: outcome.mail_source_id.clone(),
                    source_name: source_name.clone(),
                    message,
                });
            }
        }
    }
}

/// A writable CalDAV or Google **CalendarSource** that is switched on.
fn is_invitation_calendar(calendar: &CalendarSourceConfig) -> bool {
    calendar.enabled
        && calendar.writable
        && matches!(
            calendar.kind,
            CalendarSourceKind::CalDav | CalendarSourceKind::GoogleCalendar
        )
}
