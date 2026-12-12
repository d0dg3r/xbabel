//! The reply mail over SMTP submission (account-calendars 09) against a scripted SMTP server on
//! localhost: STARTTLS with a self-signed certificate the client is told to trust, then the IMAP
//! login. The commands the server saw are the protocol check; `tls ` marks those that arrived
//! inside TLS.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use xbabel_core::RsvpStatus;
use xbabel_mail::{
    InvitationReply, InvitationReplySender, LiveSmtpSender, MimeStamp, ReplyMail, SmtpLogin,
    SmtpServer, send_reply_mail,
};

/// How the scripted server behaves.
#[derive(Clone, Copy)]
enum Script {
    /// Offers STARTTLS and takes the login.
    Accepting,
    /// Offers STARTTLS and refuses the login.
    RefusingLogin,
    /// Never offers STARTTLS.
    Plain,
}

/// A self-signed certificate for `localhost`: (certificate PEM, PKCS#8 key PEM).
fn localhost_certificate() -> (String, String) {
    let certified =
        rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).expect("certificate");
    (certified.cert.pem(), certified.signing_key.serialize_pem())
}

trait Wire: Read + Write {}
impl<T: Read + Write> Wire for T {}

/// Answers SMTP commands on `wire` until `STARTTLS` (returns true) or `QUIT` (false).
fn converse(wire: &mut dyn Wire, script: Script, in_tls: bool, log: &Mutex<Vec<String>>) -> bool {
    let mut reader = BufReader::new(wire);
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            return false;
        }
        let command = line.trim_end().to_string();
        let marked = if in_tls {
            format!("tls {command}")
        } else {
            command.clone()
        };
        log.lock().unwrap().push(marked);
        let verb = command
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_uppercase();
        let reply = match verb.as_str() {
            "EHLO" if in_tls => "250-smtp.example.com\r\n250 AUTH PLAIN LOGIN\r\n".to_string(),
            "EHLO" => match script {
                Script::Plain => "250-smtp.example.com\r\n250 AUTH PLAIN LOGIN\r\n".to_string(),
                _ => "250-smtp.example.com\r\n250 STARTTLS\r\n".to_string(),
            },
            "STARTTLS" => {
                let inner = reader.get_mut();
                inner.write_all(b"220 2.0.0 Ready to start TLS\r\n").ok();
                return true;
            }
            "AUTH" => match script {
                Script::RefusingLogin => {
                    "535 5.7.8 Authentication credentials invalid\r\n".to_string()
                }
                _ => "235 2.7.0 Authentication successful\r\n".to_string(),
            },
            "DATA" => {
                reader.get_mut().write_all(b"354 Go ahead\r\n").ok();
                let mut data = String::new();
                while !data.ends_with("\r\n.\r\n") {
                    line.clear();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        return false;
                    }
                    data.push_str(&line);
                }
                "250 2.0.0 Queued\r\n".to_string()
            }
            "QUIT" => {
                reader.get_mut().write_all(b"221 2.0.0 Bye\r\n").ok();
                return false;
            }
            _ => "250 2.1.0 Ok\r\n".to_string(),
        };
        reader.get_mut().write_all(reply.as_bytes()).ok();
    }
}

/// A scripted SMTP server on 127.0.0.1. Returns its port, the certificate PEM to trust and the
/// commands it received.
fn spawn_smtp(script: Script) -> (u16, String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake smtp");
    let port = listener.local_addr().expect("addr").port();
    let (cert_pem, key_pem) = localhost_certificate();
    let identity =
        native_tls::Identity::from_pkcs8(cert_pem.as_bytes(), key_pem.as_bytes()).expect("id");
    let acceptor = native_tls::TlsAcceptor::new(identity).expect("acceptor");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        stream.write_all(b"220 smtp.example.com ESMTP\r\n").ok();
        if converse(&mut stream, script, false, &log) {
            let mut tls = acceptor.accept(stream).expect("tls handshake");
            converse(&mut tls, script, true, &log);
        }
    });
    (port, cert_pem, seen)
}

fn reply() -> (ReplyMail, MimeStamp) {
    (
        ReplyMail {
            from: "owner@example.com".into(),
            to: "organizer@example.com".into(),
            subject: "Accepted: Planung".into(),
            text: "Accepted: Planung".into(),
            calendar: "BEGIN:VCALENDAR\r\nMETHOD:REPLY\r\nEND:VCALENDAR\r\n".into(),
        },
        MimeStamp {
            date_epoch_secs: 1_797_069_600,
            boundary: "reply-boundary-1".into(),
            message_id: "<reply-1@example.com>".into(),
        },
    )
}

fn send(port: u16, cert_pem: &str) -> Result<(), String> {
    let (mail, stamp) = reply();
    send_reply_mail(
        &SmtpServer {
            host: "localhost".into(),
            port,
        },
        &SmtpLogin {
            username: "owner@example.com".into(),
            password: "app-pw".into(),
        },
        &mail,
        &stamp,
        &[cert_pem.as_bytes().to_vec()],
    )
}

#[test]
fn the_reply_goes_through_starttls_and_logs_in_with_the_imap_login() {
    let (port, cert_pem, seen) = spawn_smtp(Script::Accepting);

    send(port, &cert_pem).expect("sent");

    assert_eq!(
        *seen.lock().unwrap(),
        vec![
            "EHLO [127.0.0.1]",
            "STARTTLS",
            "tls EHLO [127.0.0.1]",
            "tls AUTH PLAIN AG93bmVyQGV4YW1wbGUuY29tAGFwcC1wdw==",
            "tls MAIL FROM:<owner@example.com>",
            "tls RCPT TO:<organizer@example.com>",
            "tls DATA",
            "tls QUIT",
        ]
    );
}

#[test]
fn a_refused_login_comes_back_as_an_error() {
    let (port, cert_pem, _seen) = spawn_smtp(Script::RefusingLogin);

    let sent = send(port, &cert_pem);

    let err = sent.expect_err("refused login");
    assert!(
        err.contains("535") && err.contains("Authentication credentials invalid"),
        "{err}"
    );
}

#[test]
fn a_server_without_starttls_gets_no_login() {
    let (port, cert_pem, seen) = spawn_smtp(Script::Plain);

    let sent = send(port, &cert_pem);

    assert!(sent.is_err(), "{sent:?}");
    assert_eq!(*seen.lock().unwrap(), vec!["EHLO [127.0.0.1]"]);
}

#[test]
fn the_live_sender_mails_the_invitation_reply_from_the_owner_to_the_organizer() {
    let (port, cert_pem, seen) = spawn_smtp(Script::Accepting);
    let invitation = xbabel_calendar::ics::parse_stored_invitation(
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:inv-1@example.com\r\n\
         DTSTART:20261215T090000Z\r\nDTEND:20261215T093000Z\r\nSUMMARY:Planung\r\n\
         ORGANIZER:mailto:organizer@example.com\r\n\
         ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
         END:VEVENT\r\nEND:VCALENDAR\r\n",
    )
    .expect("invitation");
    let sender = LiveSmtpSender {
        trusted_roots_pem: vec![cert_pem.into_bytes()],
    };

    sender
        .send_invitation_reply(
            &SmtpServer {
                host: "localhost".into(),
                port,
            },
            &SmtpLogin {
                username: "owner@example.com".into(),
                password: "app-pw".into(),
            },
            &InvitationReply {
                invitation,
                owner_address: "owner@example.com".into(),
                status: RsvpStatus::Accepted,
                subject: "Accepted: Planung".into(),
                text: "Accepted: Planung".into(),
            },
        )
        .expect("sent");

    let envelope: Vec<String> = seen
        .lock()
        .unwrap()
        .iter()
        .filter(|line| line.contains("MAIL FROM") || line.contains("RCPT TO"))
        .cloned()
        .collect();
    assert_eq!(
        envelope,
        vec![
            "tls MAIL FROM:<owner@example.com>",
            "tls RCPT TO:<organizer@example.com>",
        ]
    );
}
