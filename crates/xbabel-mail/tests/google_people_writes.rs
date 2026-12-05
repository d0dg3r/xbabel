//! Google People **AddressBookProvider** writes against an HTTP double.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use xbabel_core::{
    AccountId, AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind,
    AddressBookWrite, ContextKind,
};
use xbabel_mail::GooglePeopleProvider;

struct StoredPerson {
    display_name: String,
    emails: Vec<String>,
    phones: Vec<String>,
    resource_name: String,
    etag: String,
    /// Fields the double may return on a read. A write must not send them back.
    extra: Value,
}

#[derive(Clone)]
struct RecordedRequest {
    method: String,
    target: String,
    body: String,
    authorization: String,
}

struct PeopleState {
    next_id: u64,
    people: Vec<StoredPerson>,
    requests: Vec<RecordedRequest>,
}

struct PeopleDouble {
    base: String,
    state: Arc<Mutex<PeopleState>>,
}

impl PeopleDouble {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind people double");
        let addr = listener.local_addr().expect("people double address");
        let state = Arc::new(Mutex::new(PeopleState {
            next_id: 1,
            people: Vec::new(),
            requests: Vec::new(),
        }));
        let shared = Arc::clone(&state);
        thread::spawn(move || serve(listener, shared));
        Self {
            base: format!("http://{addr}"),
            state,
        }
    }

    fn people(&self) -> Vec<(String, Vec<String>, Vec<String>)> {
        self.state
            .lock()
            .expect("people state")
            .people
            .iter()
            .map(|person| {
                (
                    person.display_name.clone(),
                    person.emails.clone(),
                    person.phones.clone(),
                )
            })
            .collect()
    }

    fn requests(&self) -> Vec<RecordedRequest> {
        self.state.lock().expect("people state").requests.clone()
    }

    fn seed(&self, people: Vec<StoredPerson>) {
        self.state.lock().expect("people state").people = people;
    }
}

fn serve(listener: TcpListener, state: Arc<Mutex<PeopleState>>) {
    loop {
        let Ok((mut stream, _)) = listener.accept() else {
            break;
        };
        let Ok((headers, body)) = read_request(&mut stream) else {
            break;
        };
        let (method, target) = request_line(&headers);
        let authorization = header_value(&headers, "authorization");
        let mut guard = state.lock().expect("people state");
        guard.requests.push(RecordedRequest {
            method: method.clone(),
            target: target.clone(),
            body: body.clone(),
            authorization,
        });
        let response = dispatch(&mut guard, &method, &target, &body);
        drop(guard);
        let _ = stream.write_all(response.as_bytes());
    }
}

fn dispatch(state: &mut PeopleState, method: &str, target: &str, body: &str) -> String {
    let path = target.split('?').next().unwrap_or(target);
    if method == "POST" && path.ends_with("/people:createContact") {
        return create_contact(state, body);
    }
    if method == "GET" && path.ends_with("/people/me/connections") {
        return json_ok(connections_body(state));
    }
    if method == "PATCH"
        && let Some(resource_name) = resource_before(path, ":updateContact")
    {
        return update_contact(state, &resource_name, body);
    }
    if method == "DELETE"
        && let Some(resource_name) = resource_before(path, ":deleteContact")
    {
        state
            .people
            .retain(|person| person.resource_name != resource_name);
        return json_ok(json!({}));
    }
    json_status(404, json!({"error": "unhandled"}))
}

fn create_contact(state: &mut PeopleState, body: &str) -> String {
    let (display_name, emails, phones) = fields_from_body(body);
    let id = state.next_id;
    state.next_id += 1;
    let person = StoredPerson {
        display_name,
        emails,
        phones,
        resource_name: format!("people/c{id}"),
        etag: format!("etag-{id}"),
        extra: json!({}),
    };
    let response = person_json(&person);
    state.people.push(person);
    json_ok(response)
}

fn update_contact(state: &mut PeopleState, resource_name: &str, body: &str) -> String {
    let Some(person) = state
        .people
        .iter_mut()
        .find(|person| person.resource_name == resource_name)
    else {
        return json_status(404, json!({"error": "missing"}));
    };
    let (display_name, emails, phones) = fields_from_body(body);
    person.display_name = display_name;
    person.emails = emails;
    person.phones = phones;
    json_ok(person_json(person))
}

fn connections_body(state: &PeopleState) -> Value {
    json!({
        "connections": state.people.iter().map(person_json).collect::<Vec<_>>()
    })
}

fn person_json(person: &StoredPerson) -> Value {
    let mut value = json!({
        "resourceName": person.resource_name,
        "etag": person.etag,
        "names": [{ "displayName": person.display_name }],
        "emailAddresses": person.emails.iter().map(|value| json!({ "value": value })).collect::<Vec<_>>(),
        "phoneNumbers": person.phones.iter().map(|value| json!({ "value": value })).collect::<Vec<_>>(),
    });
    if let Some(extra) = person.extra.as_object() {
        for (key, item) in extra {
            value[key] = item.clone();
        }
    }
    value
}

fn fields_from_body(body: &str) -> (String, Vec<String>, Vec<String>) {
    let parsed: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let display_name = parsed["names"]
        .as_array()
        .and_then(|names| names.first())
        .and_then(|name| name["displayName"].as_str())
        .unwrap_or("")
        .to_string();
    let emails = string_values(&parsed["emailAddresses"]);
    let phones = string_values(&parsed["phoneNumbers"]);
    (display_name, emails, phones)
}

fn string_values(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["value"].as_str().map(str::to_string))
        .collect()
}

fn resource_before(path: &str, action: &str) -> Option<String> {
    let path = path.trim_start_matches('/');
    path.strip_suffix(action).map(str::to_string)
}

fn json_ok(body: Value) -> String {
    json_status(200, body)
}

fn json_status(status: u16, body: Value) -> String {
    let body = body.to_string();
    let reason = if status == 200 { "OK" } else { "Error" };
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn request_line(headers: &str) -> (String, String) {
    let mut parts = headers.lines().next().unwrap_or("").split_whitespace();
    (
        parts.next().unwrap_or("").to_string(),
        parts.next().unwrap_or("").to_string(),
    )
}

fn header_value(headers: &str, name: &str) -> String {
    headers
        .lines()
        .find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name)
                .then(|| value.trim().to_string())
        })
        .unwrap_or_default()
}

fn content_length(headers: &str) -> usize {
    header_value(headers, "content-length").parse().unwrap_or(0)
}

fn read_request(stream: &mut TcpStream) -> std::io::Result<(String, String)> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        if let Some(pos) = buf.windows(4).position(|window| window == b"\r\n\r\n") {
            break pos + 4;
        }
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            break buf.len();
        }
        buf.extend_from_slice(&tmp[..n]);
    };
    let headers = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let need = header_end + content_length(&headers);
    while buf.len() < need {
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
    }
    let end = need.min(buf.len());
    let body = String::from_utf8_lossy(&buf[header_end..end]).into_owned();
    Ok((headers, body))
}

fn one_source() -> AddressBookSourceConfig {
    AddressBookSourceConfig {
        id: "ab-google".into(),
        account_id: AccountId("personal".into()),
        kind: AddressBookSourceKind::GooglePeople,
        context: ContextKind::Personal,
        name: "People".into(),
        enabled: true,
        url: String::new(),
        username: None,
    }
}

#[test]
fn google_people_address_book_provider_creates_replaces_and_deletes_one_entry() {
    let double = PeopleDouble::start();
    let source = one_source();
    let mut provider = GooglePeopleProvider {
        source: &source,
        access_token: "google-people-token",
        api_base: &double.base,
    };

    provider
        .create_entry(AddressBookWrite {
            source_id: "ab-google".into(),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@example.com".into()],
            phones: vec!["+41791234567".into()],
        })
        .expect("create one entry");
    assert_eq!(
        double.people(),
        vec![(
            "Ada Lovelace".to_string(),
            vec!["ada@example.com".to_string()],
            vec!["+41791234567".to_string()],
        )]
    );

    provider
        .replace_entry(AddressBookWrite {
            source_id: "ab-google".into(),
            display_name: "Ada Byron".into(),
            emails: vec!["ada@example.com".into(), "ada.byron@example.com".into()],
            phones: vec!["+41790001122".into()],
        })
        .expect("replace one entry");
    assert_eq!(
        double.people(),
        vec![(
            "Ada Byron".to_string(),
            vec![
                "ada@example.com".to_string(),
                "ada.byron@example.com".to_string(),
            ],
            vec!["+41790001122".to_string()],
        )]
    );

    provider
        .remove_entry("ab-google", "ada@example.com")
        .expect("delete one entry");
    assert!(double.people().is_empty());

    let requests = double.requests();
    assert!(
        requests
            .iter()
            .all(|request| request.authorization == "Bearer google-people-token")
    );
    assert!(requests.iter().any(|request| request.method == "POST"
        && request.target.contains("people:createContact")
        && request.body.contains("Ada Lovelace")
        && request.body.contains("ada@example.com")
        && request.body.contains("+41791234567")));
    assert!(requests.iter().any(|request| request.method == "PATCH"
        && request.target.contains(":updateContact")
        && request.body.contains("Ada Byron")
        && request.body.contains("ada.byron@example.com")
        && request.body.contains("+41790001122")));
    assert!(
        requests
            .iter()
            .any(|request| request.method == "DELETE" && request.target.contains(":deleteContact"))
    );
}

#[test]
fn google_people_replace_and_delete_send_that_entry_only() {
    let double = PeopleDouble::start();
    let kept_fields = (
        "Grace Hopper".to_string(),
        vec!["grace@example.com".to_string()],
        vec!["+41795550000".to_string()],
    );
    double.seed(vec![
        StoredPerson {
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@example.com".into()],
            phones: vec!["+41791234567".into()],
            resource_name: "people/c-ada".into(),
            etag: "etag-ada".into(),
            extra: json!({
                "addresses": [{ "streetAddress": "Bahnhofstrasse 1" }],
                "photos": [{ "url": "https://example.invalid/ada.jpg" }],
                "birthdays": [{ "text": "1815-12-10" }],
                "biographies": [{ "value": "lab note" }],
                "memberships": [{
                    "contactGroupMembership": {
                        "contactGroupResourceName": "contactGroups/distribution"
                    }
                }]
            }),
        },
        StoredPerson {
            display_name: kept_fields.0.clone(),
            emails: kept_fields.1.clone(),
            phones: kept_fields.2.clone(),
            resource_name: "people/c-grace".into(),
            etag: "etag-grace".into(),
            extra: json!({
                "addresses": [{ "streetAddress": "Seestrasse 2" }],
                "photos": [{ "url": "https://example.invalid/grace.jpg" }],
                "birthdays": [{ "text": "1906-12-09" }],
                "biographies": [{ "value": "another note" }],
                "memberships": [{
                    "contactGroupMembership": {
                        "contactGroupResourceName": "contactGroups/distribution"
                    }
                }]
            }),
        },
    ]);

    let source = one_source();
    let mut provider = GooglePeopleProvider {
        source: &source,
        access_token: "google-people-token",
        api_base: &double.base,
    };
    provider
        .replace_entry(AddressBookWrite {
            source_id: "ab-google".into(),
            display_name: "Ada Byron".into(),
            emails: vec!["ada@example.com".into(), "ada.byron@example.com".into()],
            phones: vec!["+41790001122".into()],
        })
        .expect("replace Ada only");

    let after_replace = double.people();
    assert_eq!(
        after_replace,
        vec![
            (
                "Ada Byron".to_string(),
                vec![
                    "ada@example.com".to_string(),
                    "ada.byron@example.com".to_string(),
                ],
                vec!["+41790001122".to_string()],
            ),
            kept_fields.clone(),
        ]
    );

    provider
        .remove_entry("ab-google", "ada@example.com")
        .expect("delete Ada only");
    assert_eq!(double.people(), vec![kept_fields]);

    let requests = double.requests();
    let patches: Vec<_> = requests
        .iter()
        .filter(|request| request.method == "PATCH")
        .collect();
    assert_eq!(patches.len(), 1);
    assert!(patches[0].target.contains("people/c-ada:updateContact"));
    assert!(!patches[0].target.contains("c-grace"));
    assert!(patches[0].body.contains("Ada Byron"));
    assert!(patches[0].body.contains("ada.byron@example.com"));
    assert!(patches[0].body.contains("+41790001122"));
    assert!(!patches[0].body.contains("grace@example.com"));
    assert!(!patches[0].body.contains("Grace Hopper"));

    let deletes: Vec<_> = requests
        .iter()
        .filter(|request| request.method == "DELETE")
        .collect();
    assert_eq!(deletes.len(), 1);
    assert!(deletes[0].target.contains("people/c-ada:deleteContact"));
    assert!(!deletes[0].target.contains("c-grace"));

    let recorded = requests
        .iter()
        .map(|request| format!("{} {} {}", request.method, request.target, request.body))
        .collect::<Vec<_>>()
        .join("\n")
        .to_ascii_lowercase();
    for word in ["street", "photo", "birthday", "note", "distribution"] {
        assert!(
            !recorded.contains(word),
            "double recorded {word}: {recorded}"
        );
    }
}

#[test]
fn google_people_rejects_a_write_that_names_a_different_address_book_source() {
    let double = PeopleDouble::start();
    let source = one_source();
    let mut provider = GooglePeopleProvider {
        source: &source,
        access_token: "google-people-token",
        api_base: &double.base,
    };
    let mismatch = AddressBookWrite {
        source_id: "other-book".into(),
        display_name: "Ada Lovelace".into(),
        emails: vec!["ada@example.com".into()],
        phones: vec!["+41791234567".into()],
    };

    let created = provider
        .create_entry(mismatch.clone())
        .expect_err("create names a different AddressBookSource");
    let replaced = provider
        .replace_entry(mismatch)
        .expect_err("replace names a different AddressBookSource");

    assert_eq!(created.message, "write names a different AddressBookSource");
    assert_eq!(
        replaced.message,
        "write names a different AddressBookSource"
    );
    assert!(double.requests().is_empty());
    assert!(double.people().is_empty());
}
