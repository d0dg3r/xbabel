//! The Google sign-in loopback waits for the callback with the expected `state`.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;
use std::time::Duration;

use xbabel_calendar::google::OAuthLoopbackListener;

const STATE: &str = "state-loopback";

fn port_of(listener: &OAuthLoopbackListener) -> u16 {
    listener
        .redirect_uri()
        .trim_start_matches("http://127.0.0.1:")
        .trim_end_matches("/callback")
        .parse()
        .expect("port")
}

/// Sends one raw HTTP request and returns the status line of the answer.
fn request(port: u16, target: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    write!(stream, "GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").expect("send");
    let mut answer = String::new();
    let _ = stream.read_to_string(&mut answer);
    answer.lines().next().unwrap_or_default().to_string()
}

fn wait(listener: OAuthLoopbackListener) -> thread::JoinHandle<Result<String, String>> {
    thread::spawn(move || listener.wait_for_code(STATE, Duration::from_secs(5)))
}

#[test]
fn a_favicon_request_before_the_callback_does_not_end_the_wait() {
    let listener = OAuthLoopbackListener::bind().expect("bind");
    let port = port_of(&listener);
    let waiting = wait(listener);

    let favicon = request(port, "/favicon.ico");
    request(port, &format!("/callback?code=the-code&state={STATE}"));

    assert!(favicon.contains("404"), "{favicon}");
    assert_eq!(waiting.join().expect("join"), Ok("the-code".to_string()));
}

#[test]
fn a_preconnect_without_a_request_does_not_end_the_wait() {
    let listener = OAuthLoopbackListener::bind().expect("bind");
    let port = port_of(&listener);
    let waiting = wait(listener);

    drop(TcpStream::connect(("127.0.0.1", port)).expect("preconnect"));
    request(port, &format!("/callback?code=the-code&state={STATE}"));

    assert_eq!(waiting.join().expect("join"), Ok("the-code".to_string()));
}

#[test]
fn a_callback_with_a_wrong_state_does_not_end_the_wait() {
    let listener = OAuthLoopbackListener::bind().expect("bind");
    let port = port_of(&listener);
    let waiting = wait(listener);

    request(port, "/callback?code=forged&state=other");
    request(port, &format!("/callback?code=the-code&state={STATE}"));

    assert_eq!(waiting.join().expect("join"), Ok("the-code".to_string()));
}

#[test]
fn a_declined_consent_with_the_expected_state_ends_the_wait_at_once() {
    let listener = OAuthLoopbackListener::bind().expect("bind");
    let port = port_of(&listener);
    let started = std::time::Instant::now();
    let waiting = wait(listener);

    request(
        port,
        &format!("/callback?error=access_denied&state={STATE}"),
    );

    let outcome = waiting.join().expect("join");
    assert!(outcome.is_err(), "{outcome:?}");
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "waited for the timeout"
    );
}

#[test]
fn a_callback_that_arrives_in_two_parts_is_read_to_its_end() {
    let listener = OAuthLoopbackListener::bind().expect("bind");
    let port = port_of(&listener);
    let waiting = wait(listener);

    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream.write_all(b"GET /call").expect("first part");
    thread::sleep(Duration::from_millis(100));
    // Without the fix the listener has already closed this connection.
    let _ = write!(
        stream,
        "back?code=the-code&state={STATE} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"
    );

    assert_eq!(waiting.join().expect("join"), Ok("the-code".to_string()));
}
