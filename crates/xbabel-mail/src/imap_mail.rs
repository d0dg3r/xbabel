//! Generic IMAP **MailSource** with a fake mailbox for tests and a live TLS client.

use chrono::{DateTime, TimeZone, Utc};
use xbabel_core::{
    AccountId, ContextKind, InvitationScanMark, MAIL_HISTORY_WINDOW_SECS, MailMessage,
    MailProvider, MailSourceConfig, ProviderError, SecretStore,
};

use crate::imap_calendar_parts::{
    CalendarPart, InvitationScanStart, ScannedCalendarParts, scan_calendar_parts,
};
use crate::invitation_mime::calendar_text_from_mime;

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
    /// The **Invitation** scan: the calendar parts of INBOX mail from `start` on.
    fn scan_calendar_parts(
        &self,
        start: &InvitationScanStart,
    ) -> Result<ScannedCalendarParts, String>;
}

#[derive(Debug, Default, Clone)]
pub struct FakeImapMailbox {
    pub messages: Vec<MailMessage>,
    pub bodies: std::collections::HashMap<String, String>,
    /// INBOX mail for the **Invitation** scan, as raw MIME text.
    pub calendar_mails: Vec<FakeCalendarMail>,
}

/// One raw MIME mail of a `FakeImapMailbox` INBOX.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeCalendarMail {
    pub uid: u32,
    pub sent_at_epoch_secs: i64,
    pub raw_mime: String,
}

/// The `UIDVALIDITY` of every `FakeImapMailbox` INBOX.
pub const FAKE_UID_VALIDITY: u32 = 1;

impl ImapMailbox for FakeImapMailbox {
    fn list_messages(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<MailMessage>, String> {
        Ok(self
            .messages
            .iter()
            .filter(|m| {
                m.sent_at_epoch_secs >= from_epoch_secs && m.sent_at_epoch_secs <= to_epoch_secs
            })
            .cloned()
            .collect())
    }

    fn fetch_body(&self, message_id: &str) -> Result<Option<String>, String> {
        Ok(self.bodies.get(message_id).cloned())
    }

    fn scan_calendar_parts(
        &self,
        start: &InvitationScanStart,
    ) -> Result<ScannedCalendarParts, String> {
        let after = start
            .mark
            .filter(|mark| mark.uid_validity == FAKE_UID_VALIDITY)
            .map(|mark| mark.last_uid);
        let read: Vec<&FakeCalendarMail> = self
            .calendar_mails
            .iter()
            .filter(|mail| match after {
                Some(last_uid) => mail.uid > last_uid,
                None => mail.sent_at_epoch_secs >= start.since_epoch_secs,
            })
            .collect();
        let last_uid = self
            .calendar_mails
            .iter()
            .map(|mail| mail.uid)
            .chain(after)
            .max()
            .unwrap_or(0);
        Ok(ScannedCalendarParts {
            parts: read
                .into_iter()
                .filter_map(|mail| {
                    Some(CalendarPart {
                        message_uid: mail.uid,
                        calendar_text: calendar_text_from_mime(&mail.raw_mime)?,
                    })
                })
                .collect(),
            mark: Some(InvitationScanMark {
                uid_validity: FAKE_UID_VALIDITY,
                last_uid,
            }),
        })
    }
}

/// Live IMAP mailbox over TLS. Password comes from the caller (already loaded from keyring).
#[derive(Clone)]
pub struct LiveImapMailbox {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

/// Leaves the secret out (audit B10).
impl std::fmt::Debug for LiveImapMailbox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiveImapMailbox")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
}

impl LiveImapMailbox {
    pub fn from_source(source: &MailSourceConfig, password: &str) -> Result<Self, String> {
        let host = source.url.trim();
        if host.is_empty() {
            return Err("IMAP host fehlt".into());
        }
        let username = source
            .username
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "IMAP username fehlt".to_string())?;
        Ok(Self {
            host: host.to_string(),
            port: source.imap_port.unwrap_or(993),
            username: username.to_string(),
            password: password.to_string(),
        })
    }

    fn session(&self) -> Result<imap::Session<native_tls::TlsStream<std::net::TcpStream>>, String> {
        let tls = native_tls::TlsConnector::builder()
            .build()
            .map_err(|err| format!("TLS setup failed: {err}"))?;
        let client = imap::connect((self.host.as_str(), self.port), &self.host, &tls)
            .map_err(|err| format!("IMAP connect failed: {err}"))?;
        client
            .login(&self.username, &self.password)
            .map_err(|(err, _)| format!("IMAP login failed: {err}"))
    }
}

impl ImapMailbox for LiveImapMailbox {
    fn list_messages(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<MailMessage>, String> {
        let mut session = self.session()?;
        session
            .select("INBOX")
            .map_err(|err| format!("IMAP SELECT failed: {err}"))?;
        let since = Utc
            .timestamp_opt(from_epoch_secs, 0)
            .single()
            .unwrap_or_else(Utc::now)
            .format("%d-%b-%Y")
            .to_string();
        let uids = session
            .uid_search(format!("SINCE {since}"))
            .map_err(|err| format!("IMAP SEARCH failed: {err}"))?;
        if uids.is_empty() {
            let _ = session.logout();
            return Ok(Vec::new());
        }
        let uid_set = uids
            .iter()
            .map(|uid| uid.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let fetches = session
            .uid_fetch(
                uid_set,
                "(UID ENVELOPE BODY.PEEK[HEADER.FIELDS (SUBJECT FROM TO CC DATE)])",
            )
            .map_err(|err| format!("IMAP FETCH failed: {err}"))?;
        let mut messages = Vec::new();
        for fetch in fetches.iter() {
            let Some(uid) = fetch.uid else {
                continue;
            };
            let envelope = fetch.envelope();
            let subject = envelope
                .and_then(|env| env.subject.as_ref())
                .map(|s| String::from_utf8_lossy(s).into_owned())
                .unwrap_or_default();
            let from = envelope
                .and_then(|env| env.from.as_ref())
                .map(|list| {
                    list.iter()
                        .filter_map(|addr| {
                            let mailbox = addr.mailbox.as_ref()?;
                            let host = addr.host.as_ref()?;
                            Some(format!(
                                "{}@{}",
                                String::from_utf8_lossy(mailbox),
                                String::from_utf8_lossy(host)
                            ))
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let to = envelope
                .and_then(|env| env.to.as_ref())
                .map(|list| {
                    list.iter()
                        .filter_map(|addr| {
                            let mailbox = addr.mailbox.as_ref()?;
                            let host = addr.host.as_ref()?;
                            Some(format!(
                                "{}@{}",
                                String::from_utf8_lossy(mailbox),
                                String::from_utf8_lossy(host)
                            ))
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let cc = envelope
                .and_then(|env| env.cc.as_ref())
                .map(|list| {
                    list.iter()
                        .filter_map(|addr| {
                            let mailbox = addr.mailbox.as_ref()?;
                            let host = addr.host.as_ref()?;
                            Some(format!(
                                "{}@{}",
                                String::from_utf8_lossy(mailbox),
                                String::from_utf8_lossy(host)
                            ))
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let sent_at = envelope
                .and_then(|env| env.date.as_ref())
                .and_then(|raw| {
                    let text = String::from_utf8_lossy(raw);
                    DateTime::parse_from_rfc2822(text.trim())
                        .ok()
                        .map(|dt| dt.timestamp())
                })
                .unwrap_or(0);
            if sent_at < from_epoch_secs || sent_at > to_epoch_secs {
                continue;
            }
            messages.push(MailMessage {
                id: uid.to_string(),
                source_id: String::new(),
                context: ContextKind::Personal,
                subject,
                snippet: String::new(),
                sent_at_epoch_secs: sent_at,
                from,
                to,
                cc,
                bcc: Vec::new(),
                body: None,
                attachments: Vec::new(),
            });
        }
        let _ = session.logout();
        Ok(messages)
    }

    fn scan_calendar_parts(
        &self,
        start: &InvitationScanStart,
    ) -> Result<ScannedCalendarParts, String> {
        let mut session = self.session()?;
        let scanned = scan_calendar_parts(&mut session, start);
        let _ = session.logout();
        scanned
    }

    fn fetch_body(&self, message_id: &str) -> Result<Option<String>, String> {
        let mut session = self.session()?;
        session
            .select("INBOX")
            .map_err(|err| format!("IMAP SELECT failed: {err}"))?;
        let fetches = session
            .uid_fetch(message_id, "BODY.PEEK[TEXT]")
            .map_err(|err| format!("IMAP body FETCH failed: {err}"))?;
        let body = fetches
            .iter()
            .next()
            .and_then(|fetch| fetch.text())
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned());
        let _ = session.logout();
        Ok(body)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_imap_mailbox_prints_without_its_password() {
        let mailbox = LiveImapMailbox {
            host: "imap.example.org".into(),
            port: 993,
            username: "alice".into(),
            password: "imap-secret".into(),
        };
        let shown = format!("{mailbox:?}");
        assert!(!shown.contains("imap-secret"), "{shown}");
        assert!(shown.contains("imap.example.org"), "{shown}");
    }
    use xbabel_core::MailSourceKind;

    fn sample_source(host: &str, username: Option<&str>, port: Option<u16>) -> MailSourceConfig {
        MailSourceConfig {
            id: "src-imap-1".into(),
            account_id: AccountId("imap-1".into()),
            kind: MailSourceKind::Imap,
            context: ContextKind::Personal,
            name: "IMAP".into(),
            enabled: true,
            url: host.into(),
            username: username.map(str::to_string),
            imap_port: port,
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        }
    }

    #[test]
    fn live_mailbox_from_source_defaults_port_and_requires_username() {
        let ok = LiveImapMailbox::from_source(
            &sample_source("imap.example.test", Some("joe@example.test"), None),
            "secret",
        )
        .expect("from_source");
        assert_eq!(ok.host, "imap.example.test");
        assert_eq!(ok.port, 993);
        assert_eq!(ok.username, "joe@example.test");

        let err = LiveImapMailbox::from_source(
            &sample_source("imap.example.test", None, Some(143)),
            "secret",
        )
        .expect_err("username required");
        assert!(err.contains("username"));
    }
}
