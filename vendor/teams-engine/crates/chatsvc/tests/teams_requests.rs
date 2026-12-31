//! Our writes against what Teams web sends, see `fixtures/teams_requests.json`. Everything others
//! see must look the same: a refactor that changes a request fails here.

mod contract;

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Duration;

use chatsvc::cards::CardTransport;
use chatsvc::messages::{ConversationRef, EditChanges, MessageTransport, Messages};
use chatsvc::pins::CsaTransport;
use chatsvc::presence::{
    ActivityReporting, ForcedAvailability, ForcedKind, PresenceService, StatusNote,
    WorkLocationKind,
};
use chatsvc::sound_settings::{PersonalSoundSettings, SoundSettings};
use chatsvc::sounds::AlertSound;
use chatsvc::{
    ActivityFeed, ChatRequests, Conversations, HistoryShare, Result, ScheduledDrafts, ThreadMembers,
};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use session::{ApiResponse, Request, Scope};

const CHAT: &str = "19:chat@thread.v2";
const PERSON: &str = "00000000-0000-0000-0000-0000000000aa";
const SERVICE: &str = "https://teams.cloud.microsoft/api/chatsvc/emea/";
const MIDDLE_TIER: &str = "https://teams.cloud.microsoft/api/mt/emea/";
const PRESENCE_SERVICE: &str = "https://presence.teams.microsoft.com/";
const PERSONAL_PRESENCE_SERVICE: &str = "https://teams.live.com/ups/global/";
const PERSONAL_SERVICE: &str = "https://teams.live.com/api/chatsvc/consumer/";

#[derive(Default)]
struct Recorder {
    requests: Mutex<Vec<Request>>,
    answers: Mutex<VecDeque<Value>>,
}

impl MessageTransport for &Recorder {
    async fn send(&self, request: Request) -> Result<ApiResponse> {
        Ok(self.record(request))
    }
}

impl CsaTransport for &Recorder {
    async fn send(&self, request: Request) -> Result<ApiResponse> {
        Ok(self.record(request))
    }
}

impl CardTransport for &Recorder {
    async fn send(&self, request: Request, _scope: Scope) -> Result<ApiResponse> {
        Ok(self.record(request))
    }
}

impl Recorder {
    fn answering(answer: Value) -> Recorder {
        Recorder {
            answers: Mutex::new(VecDeque::from([answer])),
            ..Recorder::default()
        }
    }

    fn record(&self, request: Request) -> ApiResponse {
        self.requests.lock().unwrap().push(request);
        ApiResponse {
            status: 200,
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
            retry_after: None,
        }
    }

    fn only(&self) -> Request {
        let mut requests = self.requests.lock().unwrap();
        assert_eq!(requests.len(), 1, "{requests:?}");
        requests.pop().unwrap()
    }

    fn write(&self) -> Request {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|request| request.method.as_str() == "PUT")
            .cloned()
            .expect("a write")
    }
}

fn decoded(text: &str) -> String {
    percent_encoding::percent_decode_str(text)
        .decode_utf8()
        .unwrap()
        .into_owned()
}

fn check(name: &str, request: &Request) {
    let fixtures: Value =
        serde_json::from_str(include_str!("fixtures/teams_requests.json")).unwrap();
    let expected = &fixtures["requests"][name];
    assert!(expected.is_object(), "no fixture for {name:?}");
    assert_eq!(expected["method"], request.method.as_str(), "{name}");
    let path = expected["path"]
        .as_str()
        .unwrap()
        .replace("{conversation}", CHAT)
        .replace("{message}", "42")
        .replace("{draft}", "42")
        .replace("{endpoint}", "device")
        .replace("{person}", &format!("8:orgid:{PERSON}"));
    let service = match expected["service"].as_str() {
        Some("middle tier") => MIDDLE_TIER,
        Some("presence") => PRESENCE_SERVICE,
        Some("personal") => PERSONAL_SERVICE,
        Some("personal presence") => PERSONAL_PRESENCE_SERVICE,
        Some("provisioning") => "https://teams.cloud.microsoft/fabric/emea/templates/api/",
        _ => SERVICE,
    };
    let sent = decoded(request.url.strip_prefix(service).expect("another service"));
    assert_eq!(sent, path, "{name}");
    contract::check_body(
        name,
        expected,
        request.body.as_ref().unwrap_or(&Value::Null),
    );
}

#[tokio::test]
async fn activities_are_marked_and_removed_as_teams_does() {
    let recorder = Recorder::default();
    let feed = ActivityFeed::with_transport(&recorder, "emea");
    feed.mark_read("42").await.unwrap();
    check("mark an activity read", &recorder.only());
}

#[tokio::test]
async fn messages_are_written_as_teams_does() {
    let chat = ConversationRef::chat(CHAT);
    macro_rules! sent {
        ($recorder:expr, |$messages:ident| $write:expr) => {{
            let recorder = $recorder;
            let $messages = Messages::with_transport(&recorder, "emea");
            $write.await.unwrap();
            recorder.only()
        }};
    }
    let posted = || Recorder::answering(json!({"OriginalArrivalTime": 42}));
    let properties = json!({
        "importance": "", "subject": "Plan", "mentions": "[]", "cards": "[]", "links": "[]",
        "files": "[]", "qtdMsgs": "[]",
    });
    let request = sent!(posted(), |messages| messages.post_message(
        &chat,
        "<p>hi</p>",
        "Ada",
        &properties
    ));
    check("send a message", &request);
    let quiet = Recorder::default;
    let recorder = quiet();
    Messages::with_transport(&recorder, "emea")
        .edit_message_with(
            &chat,
            "42",
            "<p>hi</p>",
            &EditChanges {
                mentions: Some("[]"),
                subject: Some("Plan"),
                qtd_msgs: Some("[]"),
                importance: Some("high"),
                new_files: &[json!({"itemid": "f1"})],
            },
        )
        .await
        .unwrap();
    // The first request reads what the message has, so the edit keeps it.
    let request = recorder.requests.lock().unwrap().pop().unwrap();
    check("edit a message", &request);
    let request = sent!(quiet(), |messages| messages
        .soft_delete_message(&chat, "42"));
    check("delete a message", &request);
    let request = sent!(quiet(), |messages| messages.undelete_message(&chat, "42"));
    check("take a deletion back", &request);
    let request = sent!(quiet(), |messages| messages
        .set_emotion(&chat, "42", "like"));
    check("react", &request);
    let request = sent!(quiet(), |messages| messages
        .unset_emotion(&chat, "42", "like"));
    check("take a reaction back", &request);
    let forwarded = json!([{"statusCode": 201, "threadId": CHAT, "messageId": "43"}]);
    let request = sent!(Recorder::answering(forwarded), |messages| messages
        .forward_messages(CHAT, "19:other@thread.v2", &["42".to_owned()], ""));
    check("forward messages", &request);
}

#[tokio::test]
async fn personal_reactions_are_written_as_teams_does() {
    let recorder = Recorder::default();
    let messages = Messages::for_personal(&recorder);
    chatsvc::personal::set_reaction(&messages, CHAT, "42", "\u{1F525}")
        .await
        .unwrap();
    check("react on a personal account", &recorder.only());

    chatsvc::personal::unset_reaction(&messages, CHAT, "42", "\u{1F525}")
        .await
        .unwrap();
    let removals = recorder.requests.lock().unwrap();
    for request in removals.iter() {
        check("take a reaction back on a personal account", request);
    }
    // The glyph is the key this app stored a reaction under before.
    let keys: Vec<_> = removals
        .iter()
        .map(|request| request.body.as_ref().unwrap()["emotions"]["key"].clone())
        .collect();
    assert_eq!(keys, ["fire", "\u{1F525}"]);
}

#[tokio::test]
async fn group_chats_are_changed_as_teams_does() {
    let people = [PERSON.to_owned()];
    macro_rules! sent {
        (|$members:ident| $write:expr) => {{
            let recorder = Recorder::answering(json!({"id": CHAT}));
            let $members = ThreadMembers::with_transport(&recorder, "emea");
            $write.await.unwrap();
            recorder.only()
        }};
    }
    let share = HistoryShare::None;
    let request = sent!(|members| members.add(CHAT, &people, share, 1_000));
    check("add people to a chat", &request);
    let request = sent!(|members| members.remove(CHAT, PERSON));
    check("remove somebody from a chat", &request);
    let request = sent!(|members| members.set_topic(CHAT, "Plan"));
    check("rename a chat", &request);
    let request = sent!(|members| members.create_group(&people, Some("Plan")));
    check("create a group chat", &request);
}

#[tokio::test]
async fn a_personal_account_keeps_its_chosen_sound() {
    let stored = json!({"toastSettings": {"Like": true}}).to_string();
    let recorder = Recorder::answering(json!({"userPersonalSettings": stored}));
    let previous = SoundSettings::default();
    let updated = SoundSettings {
        notification_sound_type: AlertSound::Tap,
        ..previous.clone()
    };
    let sounds = PersonalSoundSettings::new(&recorder);
    sounds.write(&previous, &updated).await.unwrap();
    let request = recorder.write();
    check("choose a sound on a personal account", &request);
    let body = request.body.unwrap();
    let written: Value =
        serde_json::from_str(body["userPersonalSettings"].as_str().unwrap()).unwrap();
    assert_eq!(
        written,
        json!({"toastSettings": {"Like": true, "alertSoundType": "Tap"}})
    );

    let recorder = Recorder::answering(body);
    let sounds = PersonalSoundSettings::new(&recorder);
    assert_eq!(sounds.read(previous.ringtones).await.unwrap(), updated);
}

#[tokio::test]
async fn chats_are_marked_as_teams_does() {
    let recorder = Recorder::default();
    let chat = ConversationRef::chat(CHAT);
    let messages = Messages::with_transport(&recorder, "emea");
    messages.send_typing(&chat).await.unwrap();
    check("show that somebody types", &recorder.only());
    let conversations = Conversations::with_transport(&recorder, "emea");
    let horizon = "1000;1000;42";
    conversations.set_read_horizon(CHAT, horizon).await.unwrap();
    check("mark a chat as read", &recorder.only());
    conversations
        .set_read_bookmark(CHAT, horizon)
        .await
        .unwrap();
    check("mark a chat as unread", &recorder.only());
    conversations.set_alerts(CHAT, false).await.unwrap();
    check("mute a chat", &recorder.only());
    conversations
        .set_hidden_at(CHAT, Some(1_000))
        .await
        .unwrap();
    let hidden = std::mem::take(&mut *recorder.requests.lock().unwrap());
    let [time, history] = hidden.as_slice() else {
        panic!("{hidden:?}");
    };
    check("hide a chat, time", time);
    check("hide a chat, history", history);
}

#[tokio::test]
async fn a_chat_request_is_answered_as_teams_does() {
    macro_rules! sent {
        ($name:expr, |$requests:ident| $write:expr) => {{
            let recorder = Recorder::answering(json!({}));
            let $requests = ChatRequests::with_transports(&recorder, &recorder, "emea");
            $write.await.unwrap();
            check($name, &recorder.only());
        }};
    }
    sent!("accept the chat of a person", |requests| requests
        .accept_person(PERSON));
    sent!("accept a group chat", |requests| requests
        .accept_group(CHAT, PERSON));
    sent!("block a person", |requests| requests.block(PERSON));
    sent!("unblock a person", |requests| requests.unblock(PERSON));
}

#[tokio::test]
async fn drafts_are_written_as_teams_does() {
    let recorder = Recorder::default();
    let drafts =
        ScheduledDrafts::with_transport(&recorder, "emea").with_retry_delay(Duration::ZERO);
    let send_at = DateTime::<Utc>::from_timestamp(1_790_000_000, 0).unwrap();
    let mut draft = drafts
        .create(CHAT, "<p>hi</p>", send_at, "Ada")
        .await
        .unwrap();
    // The new draft is looked up after it was written.
    let sent = std::mem::take(&mut *recorder.requests.lock().unwrap());
    check("schedule a message", &sent[0]);
    draft.id = "42".into();
    drafts.update(&draft, "<p>hi</p>", "Ada").await.unwrap();
    check("change a scheduled message", &recorder.only());
    drafts.cancel("42").await.unwrap();
    check("delete a draft", &recorder.only());
}

#[tokio::test]
async fn the_status_is_set_as_teams_does() {
    let recorder = Recorder::default();
    let presence = PresenceService::with_transport(&recorder);
    let until = DateTime::<Utc>::from_timestamp(1_790_000_000, 0).unwrap();
    let forced = |kind, expires_at| ForcedAvailability { kind, expires_at };
    let busy = forced(ForcedKind::Busy, Some(until));
    presence.set_availability(Some(&busy)).await.unwrap();
    check("set the status", &recorder.only());
    let offline = forced(ForcedKind::Offline, None);
    presence.set_availability(Some(&offline)).await.unwrap();
    check("show as offline", &recorder.only());
    presence.set_availability(None).await.unwrap();
    check("reset the status", &recorder.only());
    let note = StatusNote {
        text: "In a workshop".into(),
        show_when_messaged: true,
        expires_at: Some(until),
    };
    presence.set_note(Some(&note)).await.unwrap();
    check("set the status message", &recorder.only());
    presence
        .set_work_location(Some((WorkLocationKind::Office, until)))
        .await
        .unwrap();
    check("set the work location", &recorder.only());
    presence.report_activity("device", true).await.unwrap();
    check("report activity", &recorder.only());
    presence
        .register_endpoint("device", ActivityReporting::Transport)
        .await
        .unwrap();
    check("register this device", &recorder.only());
    presence.unregister_endpoint("device").await.unwrap();
    check("remove this device", &recorder.only());
}

#[tokio::test]
async fn a_personal_status_is_set_as_teams_does() {
    let recorder = Recorder::default();
    let device = Some("device".to_owned());
    let presence = chatsvc::personal::presence_service_with(&recorder, device);
    let busy = ForcedAvailability {
        kind: ForcedKind::Busy,
        expires_at: None,
    };
    presence.set_availability(Some(&busy)).await.unwrap();
    let request = recorder.only();
    check("set the status of a personal account", &request);
    for (name, value) in [
        ("x-ms-client-consumer-type", "teams4life"),
        ("x-ms-client-type", "cdlworker"),
        ("behavioroverride", "redirectAs404"),
        ("x-ms-endpoint-id", "device"),
    ] {
        let sent: Vec<_> = request
            .headers
            .iter()
            .filter(|(sent, _)| sent == name)
            .collect();
        assert_eq!(sent.len(), 1, "{name}");
        assert_eq!(sent[0].1, value);
    }
    presence.set_availability(None).await.unwrap();
    check("reset the status of a personal account", &recorder.only());
    presence
        .register_endpoint("device", ActivityReporting::Transport)
        .await
        .unwrap();
    check(
        "register this device for a personal account",
        &recorder.only(),
    );
    let endpoint = chatsvc::TrouterEndpoint {
        endpoint_id: "device".to_owned(),
        trouter_uri: "https://trouter.example.test/unifiedPresenceService".to_owned(),
    };
    let me = ["8:live:someone".to_owned()];
    presence.follow_only(&endpoint, &me).await.unwrap();
    check("follow the own personal status", &recorder.only());
}

#[tokio::test]
async fn sharing_a_channel_is_written_as_teams_does() {
    use chatsvc::{ChannelShare, SharedChannel, TeamAdmin};

    let recorder = Recorder::default();
    let admin = TeamAdmin::with_transports(&recorder, &recorder, "emea");
    let channel = SharedChannel {
        team_group_id: "group",
        substrate_group_id: "shared",
        tenant_id: "tenant",
    };
    let person = || vec!["person".to_owned()];
    let own_team = ChannelShare::Team {
        group_id: "own".to_owned(),
        thread_id: "19:own@thread.tacv2".to_owned(),
    };
    for (fixture, with) in [
        (
            "share a channel with people",
            ChannelShare::People(person()),
        ),
        (
            "invite a team owner to a channel",
            ChannelShare::TeamOwners(person()),
        ),
        ("share a channel with an own team", own_team),
    ] {
        let refused = admin.share_channel(channel, &with).await.unwrap();
        assert!(refused.is_empty());
        check(fixture, &recorder.only());
    }
}
