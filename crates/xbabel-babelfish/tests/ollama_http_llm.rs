use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use xbabel_babelfish::{BabelfishLlm, DraftTarget, OllamaHttpLlm, create_summary_draft};
use xbabel_core::{AccountId, ContextKind};
use xbabel_store::{DraftStore, SqliteHubStore};

fn serve_once_capture(response_body: &str) -> (String, Arc<Mutex<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let payload = response_body.to_string();
    let captured = Arc::new(Mutex::new(String::new()));
    let captured_thread = Arc::clone(&captured);
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 16384];
            let n = stream.read(&mut buf).unwrap_or(0);
            *captured_thread.lock().unwrap() = String::from_utf8_lossy(&buf[..n]).into_owned();
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    thread::sleep(Duration::from_millis(20));
    (format!("http://127.0.0.1:{port}"), captured)
}

#[test]
fn ollama_http_llm_summarize_returns_message_content() {
    let (base, _) =
        serve_once_capture(r#"{"message":{"role":"assistant","content":"Ship Friday; Bob ack."}}"#);
    let llm = OllamaHttpLlm::new(&base, "llama3.2");
    let body = llm
        .summarize("Alice: ship Friday\nBob: ack")
        .expect("ollama summarize");
    assert_eq!(body, "Ship Friday; Bob ack.");
}

#[test]
fn ollama_http_llm_posts_configured_model_to_api_chat() {
    let (base, captured) = serve_once_capture(r#"{"message":{"role":"assistant","content":"ok"}}"#);
    let llm = OllamaHttpLlm::new(&base, "xbabel-test-model");
    llm.summarize("whitelist only").expect("summarize");

    let req = captured.lock().unwrap().clone();
    assert!(
        req.starts_with("POST /api/chat "),
        "expected POST /api/chat, got: {req}"
    );
    let body = req.split("\r\n\r\n").nth(1).expect("http body");
    assert!(
        body.contains("\"model\":\"xbabel-test-model\""),
        "request must use configured model: {body}"
    );
    assert!(
        body.contains("whitelist only"),
        "request must include whitelist text: {body}"
    );
    assert!(
        !body.contains("xoxp-") && !body.contains("refresh_token") && !body.contains("Bearer "),
        "prompt must not contain tokens: {body}"
    );
}

#[test]
fn ollama_http_llm_unreachable_returns_error() {
    // Nothing listens on this port — connection must fail honestly.
    let llm = OllamaHttpLlm::new("http://127.0.0.1:9", "llama3.2");
    let err = llm
        .summarize("Alice: hi")
        .expect_err("unreachable ollama must not fake-succeed");
    assert!(
        err.message.contains("ollama"),
        "error should mention ollama: {}",
        err.message
    );
}

#[test]
fn ollama_unreachable_create_summary_draft_writes_nothing() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory store");
    let llm = OllamaHttpLlm::new("http://127.0.0.1:9", "llama3.2");
    let target = DraftTarget {
        id: "draft-ollama-fail".into(),
        context_id: ContextKind::Work,
        account_id: AccountId("acc-1".into()),
        conversation_id: Some("conv-1".into()),
    };

    let err = create_summary_draft(&llm, &mut store, &target, "Alice: hi")
        .expect_err("must not fake-succeed when ollama is down");
    assert!(err.message.contains("ollama"), "{}", err.message);

    let listed = store
        .list_drafts_by_context(ContextKind::Work)
        .expect("list drafts");
    assert!(listed.is_empty(), "no draft on ollama failure: {listed:?}");
}

#[test]
fn ollama_http_llm_translate_returns_message_content() {
    let (base, captured) =
        serve_once_capture(r#"{"message":{"role":"assistant","content":"Schiff am Freitag"}}"#);
    let llm = OllamaHttpLlm::new(&base, "llama3.2");
    let body = llm
        .translate("Ship on Friday", "de-CH")
        .expect("ollama translate");
    assert_eq!(body, "Schiff am Freitag");

    let req = captured.lock().unwrap().clone();
    let req_body = req.split("\r\n\r\n").nth(1).expect("http body");
    assert!(req_body.contains("Ship on Friday"));
    assert!(req_body.contains("de-CH"));
    assert!(!req_body.contains("xoxp-") && !req_body.contains("Bearer "));
}

#[test]
fn the_ollama_client_refuses_plain_http_to_another_machine_before_any_request() {
    let llm = OllamaHttpLlm::new("http://ollama.lan:11434", "llama3");
    let err = llm.summarize("Geheimer Verlauf").expect_err("refused");
    assert_eq!(err.to_string(), xbabel_babelfish::OLLAMA_NOT_LOCAL);
}

#[test]
fn an_ollama_that_does_not_answer_in_time_is_a_timeout() {
    // Accepts the connection in its backlog and never answers.
    let silent = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", silent.local_addr().expect("address"));
    let llm = OllamaHttpLlm::with_time_limit(base, "llama3", std::time::Duration::from_millis(200));
    let err = llm.summarize("Alice: hi").expect_err("no answer");
    assert_eq!(err.message, xbabel_babelfish::OLLAMA_TIMED_OUT);
}

#[test]
fn an_ollama_that_stops_in_the_middle_of_its_answer_is_a_timeout() {
    use std::io::{Read, Write};
    let half = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", half.local_addr().expect("address"));
    let server = std::thread::spawn(move || {
        let (mut stream, _) = half.accept().expect("accept");
        let _ = stream.read(&mut [0; 4096]);
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 900\r\n\r\n{");
        // Holds the connection until the client gives up.
        let _ = stream.read_to_end(&mut Vec::new());
    });
    let llm = OllamaHttpLlm::with_time_limit(base, "llama3", std::time::Duration::from_millis(200));
    let err = llm.summarize("Alice: hi").expect_err("half an answer");
    assert_eq!(err.message, xbabel_babelfish::OLLAMA_TIMED_OUT);
    drop(llm);
    server.join().expect("server");
}
