//! Messages a rule blocked or warns about (hub-upstream-ui-ports 34).

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatLine, MessagePart, PolicyMark, PolicyRule};
use xbabel_teams::org_chat::{fetch_org_message, list_org_conversations};

struct OneAnswer(Value);

impl MessageTransport for &OneAnswer {
    async fn send(&self, _: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self.0.clone(),
            retry_after: None,
        })
    }
}

/// A message with a text, a picture and `properties` from Ada, as Teams stores it.
fn message(properties: Value) -> Value {
    json!({
        "id": "1",
        "from": "https://teams.microsoft.com/v1/users/ME/contacts/8:orgid:ada",
        "imdisplayname": "Ada",
        "messagetype": "RichText/Html",
        "content": "<p>secret <a href=\"https://example.com\">plan</a></p>\
    <img src=\"https://eu-api.asm.skype.com/v1/objects/0-a/views/imgo\">",
        "properties": properties,
    })
}

async fn read_by(reader: &str, properties: Value) -> ChatLine {
    let transport = OneAnswer(message(properties));
    fetch_org_message(&transport, "19:a@thread.v2", "1", "emea", reader)
        .await
        .expect("message")
        .expect("line")
}

fn marks(line: &ChatLine) -> Vec<PolicyMark> {
    let mark = |part: &MessagePart| match part {
        MessagePart::Policy(mark) => Some(*mark),
        _ => None,
    };
    line.parts.iter().filter_map(mark).collect()
}

#[tokio::test]
async fn a_message_without_a_rule_is_unchanged() {
    let plain = read_by("bob", json!({})).await;
    assert_eq!((plain.body.as_str(), plain.parts.len()), ("secret plan", 1));
    assert_eq!(marks(&plain), []);
    // Looked at and allowed, or something this Hub does not know.
    for violation in [
        json!({"state": 0, "violationType": "dlp"}),
        json!({"state": 1, "violationType": "new"}),
        Value::Null,
        json!("no json"),
    ] {
        let line = read_by("bob", json!({ "policyViolation": violation })).await;
        assert_eq!(line, plain);
    }
}

#[tokio::test]
async fn only_the_sender_reads_a_blocked_message() {
    let violation = json!({"state": 1, "violationType": "dlp"});
    let blocked = PolicyMark {
        rule: PolicyRule::Organization,
        blocked: true,
    };
    // Teams writes the object, or its text.
    for violation in [violation.clone(), json!(violation.to_string())] {
        let properties = json!({ "policyViolation": violation });
        let others = read_by("bob", properties.clone()).await;
        assert_eq!(others.body, "");
        assert_eq!(others.parts, [MessagePart::Policy(blocked)]);
        assert!(others.links.is_empty() && others.own_text.is_none());
        assert_eq!(others.sender_name.as_deref(), Some("Ada"));

        let own = read_by("ada", properties).await;
        assert_eq!((own.body.as_str(), own.parts.len()), ("secret plan", 2));
        assert_eq!(marks(&own), [blocked]);
    }
}

#[tokio::test]
async fn each_rule_has_its_mark() {
    for (kind, state, rule) in [
        ("ZAP", 1, PolicyRule::HarmfulContent),
        ("wft", 1, PolicyRule::FileType),
        ("mu", 2, PolicyRule::HarmfulLink),
        ("pd", 2, PolicyRule::Phishing),
        ("cc", 1, PolicyRule::Organization),
    ] {
        let violation = json!({"state": state, "violationType": kind});
        let line = read_by("bob", json!({ "policyViolation": violation })).await;
        let blocked = state == 1;
        assert_eq!(marks(&line), [PolicyMark { rule, blocked }], "{kind}");
        assert_eq!(line.body.is_empty(), blocked, "{kind}");
    }
}

#[tokio::test]
async fn only_the_sender_learns_that_the_organisation_flagged_a_message() {
    let properties = json!({"policyViolation": {"state": 2, "violationType": "dlp"}});
    let own = read_by("ada", properties.clone()).await;
    let flagged = PolicyMark {
        rule: PolicyRule::Organization,
        blocked: false,
    };
    assert_eq!(marks(&own), [flagged]);
    let others = read_by("bob", properties).await;
    assert_eq!(others, read_by("bob", json!({})).await);
}

#[tokio::test]
async fn the_list_does_not_show_the_words_of_a_blocked_message() {
    let latest = |state: u64| {
        let violation = json!({"policyViolation": {"state": state, "violationType": "dlp"}});
        async move {
            let transport = OneAnswer(json!({
                "conversations": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "threadProperties": {"topic": "Ada"},
                    "lastMessage": message(violation),
                }],
                "_metadata": {},
            }));
            let org = AccountId("org".into());
            let list = list_org_conversations(&transport, &org, "emea").await;
            list.expect("list")[0].latest_line.clone()
        }
    };
    assert_eq!(latest(2).await, "secret plan");
    assert_eq!(latest(1).await, "");
}
