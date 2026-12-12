//! **Invitation**s of IMAP **MailSource**s: the **InvitationCalendar** assignment, the scans a
//! sync starts, and the marks their outcomes leave. The scans themselves run in the background
//! (`xbabel_mail::run_invitation_scans`); nothing here touches the network.

use super::*;
use xbabel_core::{MailSourceConfig, MailSourceKind};
use xbabel_mail::{InvitationScan, InvitationScanOutcome, InvitationScanStart};

/// «Einladungen eintragen in» for one IMAP **MailSource** on its **Account** card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsInvitationCalendarCard {
    pub mail_source_id: String,
    /// «Einladungen eintragen in» in the active **InterfaceLanguage**.
    pub label: String,
    /// An **InvitationCalendar** is assigned.
    pub enabled: bool,
    /// The assigned **InvitationCalendar**; while none is assigned, the default
    /// **CalendarSource** of the mailbox's **Context** when it can be one (offered, not on).
    pub selected_source_id: Option<String>,
    /// The **CalendarSource**s that can be the **InvitationCalendar**.
    pub choices: Vec<SettingsInvitationCalendarChoice>,
    /// «Antworten auf Einladungen senden über» in the active **InterfaceLanguage**.
    pub smtp_host_label: String,
    /// The SMTP server for the replies to **Invitation**s: the saved one, else the IMAP host.
    pub smtp_host: String,
}

/// One **CalendarSource** offered as **InvitationCalendar**, with its **Account** label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsInvitationCalendarChoice {
    pub source_id: String,
    pub name: String,
    pub account_label: String,
}

/// The first scan after an assignment reads the INBOX this far back.
const FIRST_SCAN_SECS: i64 = 30 * 86_400;

impl HubController {
    /// One card per IMAP **MailSource** of the **Account**.
    pub fn settings_invitation_calendar_cards(
        &self,
        account_id: &AccountId,
    ) -> Vec<SettingsInvitationCalendarCard> {
        let eligible: Vec<String> = self
            .config
            .calendar_sources
            .iter()
            .filter(|calendar| is_invitation_calendar(calendar))
            .map(|calendar| calendar.id.clone())
            .collect();
        let choices: Vec<SettingsInvitationCalendarChoice> = self
            .settings_mixed_calendar_rows()
            .into_iter()
            .filter(|row| eligible.contains(&row.source_id))
            .map(|row| SettingsInvitationCalendarChoice {
                source_id: row.source_id,
                name: row.name,
                account_label: row.account_label,
            })
            .collect();
        self.config
            .mail_sources
            .iter()
            .filter(|source| {
                &source.account_id == account_id && source.kind == MailSourceKind::Imap
            })
            .map(|source| {
                let context_default = match source.context {
                    ContextKind::Work => self.config.work_default_calendar_id.clone(),
                    ContextKind::Personal => self.config.personal_default_calendar_id.clone(),
                };
                let offered = context_default.filter(|id| eligible.contains(id));
                SettingsInvitationCalendarCard {
                    mail_source_id: source.id.clone(),
                    label: self.settings_invitation_calendar_label().to_string(),
                    enabled: source.invitation_calendar_id.is_some(),
                    selected_source_id: source.invitation_calendar_id.clone().or(offered),
                    choices: choices.clone(),
                    smtp_host_label: self.settings_invitation_smtp_host_label().to_string(),
                    smtp_host: smtp_host(source).to_string(),
                }
            })
            .collect()
    }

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

    /// Saves the SMTP server for the replies of an IMAP **MailSource**.
    pub fn set_mail_smtp_host(
        &mut self,
        mail_source_id: &str,
        host: &str,
    ) -> Result<(), StoreError> {
        let unknown = self.settings_unknown_source(mail_source_id);
        let source = self
            .config
            .mail_sources
            .iter_mut()
            .find(|source| source.id == mail_source_id && source.kind == MailSourceKind::Imap)
            .ok_or_else(|| StoreError::new(unknown))?;
        // Blank: the IMAP host again.
        let host = host.trim();
        source.smtp_host = (!host.is_empty()).then(|| host.to_string());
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

/// The SMTP server for the replies of an IMAP **MailSource**: the saved one, else its IMAP host.
pub(super) fn smtp_host(source: &MailSourceConfig) -> &str {
    source
        .smtp_host
        .as_deref()
        .unwrap_or(source.url.as_str())
        .trim()
}
