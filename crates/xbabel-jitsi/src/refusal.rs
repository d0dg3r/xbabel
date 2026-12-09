//! Refusal classification: which stanza from the server means the meeting cannot be joined
//! natively, and why. A pure function over captured stanzas.

use xbabel_core::MeetingRefusal;

use crate::xml::Elem;

/// The disco feature a jitsi-meet client with E2EE on announces in its presence.
const E2EE_FEATURE: &str = "https://jitsi.org/meet/e2ee";

/// The refusal Jicofo's reply to the conference request carries, if any. Only here does an IQ
/// `not-authorized` mean the deployment admits signed-in users only.
pub fn classify_conference_reply(reply: &Elem) -> Option<MeetingRefusal> {
    let not_authorized = reply
        .child("error")
        .is_some_and(|error| error.child("not-authorized").is_some());
    if not_authorized && reply.name == "iq" {
        return Some(MeetingRefusal::SignInRequired);
    }
    classify(reply)
}

/// The refusal `stanza` carries, if any. An IQ `not-authorized` is none: during a live
/// **Call** it answers some other request, not the join.
pub fn classify(stanza: &Elem) -> Option<MeetingRefusal> {
    if let Some(error) = stanza.child("error") {
        return classify_error(stanza, error);
    }
    if let Some(requirements) = stanza.child("client-requirements") {
        return client_requirements(requirements);
    }
    if let Some(conference) = stanza.child("conference") {
        return conference_result(conference);
    }
    if stanza.name == "presence" && e2ee_presence(stanza) {
        return Some(MeetingRefusal::E2ee);
    }
    None
}

/// The server does not refuse an E2EE room; only a **Participant**'s presence shows it.
fn e2ee_presence(presence: &Elem) -> bool {
    let enabled = presence
        .child("jitsi_participant_e2ee.enabled")
        .is_some_and(|e| e.text.trim() == "true");
    let feature = presence
        .child("features")
        .is_some_and(|features| features.all("feature").any(|f| f.a("var") == E2EE_FEATURE));
    enabled || feature
}

/// Jicofo's answer to the conference request.
fn conference_result(conference: &Elem) -> Option<MeetingRefusal> {
    if !conference.a("vnode").is_empty() {
        return Some(MeetingRefusal::Unsupported);
    }
    let authentication = conference
        .all("property")
        .any(|p| p.a("name") == "authentication" && p.a("value") == "true");
    authentication.then_some(MeetingRefusal::SignInRequired)
}

fn classify_error(stanza: &Elem, error: &Elem) -> Option<MeetingRefusal> {
    if error.child("not-authorized").is_some() {
        // In the MUC it is the room password; `classify_conference_reply` reads the IQ case.
        return (stanza.name == "presence").then_some(MeetingRefusal::PasswordRequired);
    }
    if error.child("registration-required").is_some() {
        // `<waiting-for-host/>` comes with a `<lobbyroom>` too; it is what tells the two apart.
        if error.child("waiting-for-host").is_some() {
            return Some(MeetingRefusal::WaitingForHost);
        }
        if error.child("lobbyroom").is_some() {
            return Some(MeetingRefusal::Lobby);
        }
    }
    None
}

/// Jicofo `<client-requirements action="reject">`: refused only for a hard missing feature.
fn client_requirements(requirements: &Elem) -> Option<MeetingRefusal> {
    if requirements.a("action") != "reject" {
        return None;
    }
    let hard: Vec<String> = requirements
        .all("missing-feature")
        .filter(|feature| feature.a("level") == "hard")
        .map(|feature| feature.a("name").to_string())
        .collect();
    (!hard.is_empty()).then_some(MeetingRefusal::ClientRefused(hard))
}
