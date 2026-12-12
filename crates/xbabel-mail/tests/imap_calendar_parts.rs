//! The **Invitation** scan of an IMAP INBOX against a scripted IMAP server (account-calendars 06).
//! The server answers each command by its text; the commands it saw are the protocol check.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use xbabel_core::InvitationScanMark;
use xbabel_mail::{CalendarPart, InvitationScanStart, scan_calendar_parts};

/// 2026-11-12 08:00 UTC: the first scan searches from this day.
const SINCE: i64 = 1_794_470_400;

/// Mail 40 is plain text; mail 41 carries a quoted-printable `text/calendar` part as part 2.
fn inbox_answer(command: &str) -> String {
    let calendar =
        "BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nSUMMARY:Planung f=C3=BCr Q1\r\nEND:VCALENDAR\r\n";
    match command {
        "EXAMINE \"INBOX\"" => {
            "* 2 EXISTS\r\n* OK [UIDVALIDITY 7] UIDs valid\r\n* OK [UIDNEXT 42] next\r\n".into()
        }
        "UID SEARCH SINCE 12-Nov-2026" => "* SEARCH 40 41\r\n".into(),
        "UID SEARCH UID 42:*" => "* SEARCH 41\r\n".into(),
        "UID FETCH 40,41 (UID BODYSTRUCTURE)" => "* 1 FETCH (UID 40 BODYSTRUCTURE \
             (\"TEXT\" \"PLAIN\" (\"CHARSET\" \"utf-8\") NIL NIL \"7BIT\" 5 1))\r\n\
             * 2 FETCH (UID 41 BODYSTRUCTURE ((\"TEXT\" \"PLAIN\" (\"CHARSET\" \"utf-8\") NIL NIL \
             \"7BIT\" 17 1)(\"TEXT\" \"CALENDAR\" (\"CHARSET\" \"utf-8\" \"METHOD\" \"REQUEST\") \
             NIL NIL \"QUOTED-PRINTABLE\" 76 4) \"ALTERNATIVE\"))\r\n"
            .into(),
        "UID FETCH 41 BODY.PEEK[2]" => format!(
            "* 2 FETCH (UID 41 BODY[2] {{{}}}\r\n{calendar})\r\n",
            calendar.len()
        ),
        _ => String::new(),
    }
}

/// A scripted IMAP server on localhost. Returns its address and the commands it received.
fn spawn_imap(answer: fn(&str) -> String) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake imap");
    let addr = listener.local_addr().expect("addr").to_string();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("accept");
        let mut writer = stream.try_clone().expect("clone");
        let mut reader = BufReader::new(stream);
        writer.write_all(b"* OK IMAP4rev1 ready\r\n").ok();
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 0 {
            let (tag, command) = line.trim_end().split_once(' ').unwrap_or(("*", ""));
            log.lock().unwrap().push(command.to_string());
            let reply = if command.starts_with("LOGOUT") {
                format!("* BYE\r\n{tag} OK done\r\n")
            } else {
                format!("{}{tag} OK done\r\n", answer(command))
            };
            writer.write_all(reply.as_bytes()).ok();
            line.clear();
        }
    });
    (addr, seen)
}

fn session(addr: &str) -> imap::Session<TcpStream> {
    let mut client = imap::Client::new(TcpStream::connect(addr).expect("connect"));
    client.read_greeting().expect("greeting");
    client
        .login("owner@example.com", "pw")
        .map_err(|(err, _)| err)
        .expect("login")
}

#[test]
fn the_first_scan_returns_the_decoded_calendar_part_of_an_invitation_mail() {
    let (addr, _) = spawn_imap(inbox_answer);

    let scanned = scan_calendar_parts(
        &mut session(&addr),
        &InvitationScanStart {
            since_epoch_secs: SINCE,
            mark: None,
        },
    )
    .expect("scan");

    assert_eq!(
        scanned.parts,
        vec![CalendarPart {
            message_uid: 41,
            calendar_text:
                "BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nSUMMARY:Planung für Q1\r\nEND:VCALENDAR\r\n"
                    .into(),
        }]
    );
}

#[test]
fn the_scan_asks_for_bodystructure_and_fetches_only_the_calendar_part() {
    let (addr, seen) = spawn_imap(inbox_answer);

    scan_calendar_parts(
        &mut session(&addr),
        &InvitationScanStart {
            since_epoch_secs: SINCE,
            mark: None,
        },
    )
    .expect("scan");

    let fetches: Vec<String> = seen
        .lock()
        .unwrap()
        .iter()
        .filter(|command| command.starts_with("UID FETCH"))
        .cloned()
        .collect();
    assert_eq!(
        fetches,
        vec![
            "UID FETCH 40,41 (UID BODYSTRUCTURE)".to_string(),
            "UID FETCH 41 BODY.PEEK[2]".to_string(),
        ]
    );
}

#[test]
fn the_scan_marks_the_inbox_up_to_the_uid_before_uidnext() {
    let (addr, _) = spawn_imap(inbox_answer);

    let scanned = scan_calendar_parts(
        &mut session(&addr),
        &InvitationScanStart {
            since_epoch_secs: SINCE,
            mark: None,
        },
    )
    .expect("scan");

    assert_eq!(
        scanned.mark,
        Some(InvitationScanMark {
            uid_validity: 7,
            last_uid: 41,
        })
    );
}

#[test]
fn a_later_scan_reads_no_mail_at_or_below_the_mark() {
    let (addr, _) = spawn_imap(inbox_answer);

    let scanned = scan_calendar_parts(
        &mut session(&addr),
        &InvitationScanStart {
            since_epoch_secs: SINCE,
            mark: Some(InvitationScanMark {
                uid_validity: 7,
                last_uid: 41,
            }),
        },
    )
    .expect("scan");

    assert_eq!(scanned.parts, Vec::new());
}
