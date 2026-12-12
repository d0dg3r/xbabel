//! Sends the reply to an **Invitation** over SMTP submission: STARTTLS is required (never a
//! plain login), then the IMAP login and its keyring password. Blocking, like the IMAP client;
//! `lettre` on `native-tls`, the TLS stack the IMAP client already uses.

use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Certificate, Tls, TlsParameters};
use lettre::{SmtpTransport, Transport};

use crate::reply_mail::{MimeStamp, ReplyMail, reply_message};

/// The SMTP submission server of an IMAP **MailSource**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmtpServer {
    pub host: String,
    pub port: u16,
}

/// The login on the SMTP server: the IMAP login and its password.
#[derive(Clone, PartialEq, Eq)]
pub struct SmtpLogin {
    pub username: String,
    pub password: String,
}

impl std::fmt::Debug for SmtpLogin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SmtpLogin")
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
}

/// Sends `mail` through `server`. `trusted_roots_pem` adds certificates to the system roots
/// (a test server's self-signed one); empty in the **Hub**.
pub fn send_reply_mail(
    server: &SmtpServer,
    login: &SmtpLogin,
    mail: &ReplyMail,
    stamp: &MimeStamp,
    trusted_roots_pem: &[Vec<u8>],
) -> Result<(), String> {
    let message = reply_message(mail, stamp)?;
    let mut tls = TlsParameters::builder(server.host.clone());
    for pem in trusted_roots_pem {
        let root = Certificate::from_pem(pem).map_err(|err| format!("SMTP trusted root: {err}"))?;
        tls = tls.add_root_certificate(root);
    }
    let tls = tls
        .build_native()
        .map_err(|err| format!("SMTP TLS setup failed: {err}"))?;
    let transport = SmtpTransport::builder_dangerous(server.host.clone())
        .port(server.port)
        .tls(Tls::Required(tls))
        .credentials(Credentials::new(
            login.username.clone(),
            login.password.clone(),
        ))
        .timeout(Some(std::time::Duration::from_secs(30)))
        .build();
    transport
        .send(&message)
        .map(|_| ())
        .map_err(|err| format!("SMTP send failed: {err}"))
}
