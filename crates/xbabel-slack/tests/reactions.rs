//! Reactions on Slack messages: read from history, set with `reactions.add`.

mod common;

use common::{provider, serve};
use xbabel_core::{ChatProvider, MessagePart};

/// The reaction keys of the one history message that carries `reactions`, in order.
fn reaction_keys(reactions: &str) -> Vec<String> {
    let history =
        format!(r#"{{"ok":true,"messages":[{{"ts":"1.0","text":"hi","reactions":{reactions}}}]}}"#);
    let (base, _) = serve(move |_| history.clone());
    let lines = provider(base).latest_messages("D1").expect("history");
    lines[0]
        .parts
        .iter()
        .filter_map(|part| match part {
            MessagePart::Reaction { key, .. } => Some(key.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn history_counts_a_reaction_with_slacks_count_when_the_user_list_is_shorter() {
    let keys = reaction_keys(r#"[{"name":"+1","users":["U1","U2"],"count":3}]"#);
    assert_eq!(keys, ["👍", "👍", "👍"]);
}

#[test]
fn history_shows_a_skin_tone_as_the_base_emoji() {
    let keys = reaction_keys(r#"[{"name":"+1::skin-tone-3","users":["U1"],"count":1}]"#);
    assert_eq!(keys, ["👍"]);
}

#[test]
fn history_shows_a_standard_emoji_as_its_glyph_and_a_custom_one_by_name() {
    let keys = reaction_keys(
        r#"[{"name":"tada","users":["U1"],"count":1},{"name":"party-parrot","users":["U2"],"count":1}]"#,
    );
    assert_eq!(keys, ["🎉", ":party-parrot:"]);
}

#[test]
fn history_shows_slacks_emoji_names_as_their_glyphs() {
    for (name, glyph) in [
        ("thinking_face", "🤔"),
        ("hugging_face", "🤗"),
        ("face_with_rolling_eyes", "🙄"),
        ("rolling_on_the_floor_laughing", "🤣"),
        ("man-shrugging", "🤷\u{200d}♂\u{fe0f}"),
        ("flag-de", "🇩🇪"),
        ("face_palm", "🤦"),
        ("large_green_circle", "🟢"),
        ("smiling_face_with_3_hearts", "🥰"),
        ("woman-gesturing-ok", "🙆\u{200d}♀\u{fe0f}"),
    ] {
        let keys = reaction_keys(&format!(r#"[{{"name":"{name}","count":1}}]"#));
        assert_eq!(keys, [glyph], "{name}");
    }
}

fn request_to<'a>(requests: &'a [String], method: &str) -> &'a str {
    requests
        .iter()
        .find(|request| request.contains(method))
        .map(String::as_str)
        .unwrap_or_else(|| panic!("no {method} request"))
}

#[test]
fn like_heart_and_laugh_send_reactions_add_with_the_slack_names() {
    for (offered, sent) in [("like", "%2B1"), ("heart", "heart"), ("laugh", "joy")] {
        let (base, requests) = serve(|_| r#"{"ok":true}"#.into());
        provider(base)
            .add_reaction("D1", "1700000000.000100", offered)
            .expect("react");
        let requests = requests.lock().expect("requests");
        let request = request_to(&requests, "POST /reactions.add ");
        let body = request.split("\r\n\r\n").nth(1).expect("body");
        assert_eq!(
            body,
            format!("channel=D1&timestamp=1700000000.000100&name={sent}")
        );
    }
}

#[test]
fn a_reaction_slack_already_has_counts_as_set() {
    let (base, _) = serve(|_| r#"{"ok":false,"error":"already_reacted"}"#.into());
    provider(base)
        .add_reaction("D1", "1700000000.000100", "like")
        .expect("already set is a success");
}

#[test]
fn sign_in_asks_for_reactions_write_beside_todays_scopes() {
    let pkce = xbabel_slack::SlackOauthPkce::generate("client", "http://127.0.0.1:9/callback");
    let url = url::Url::parse(&pkce.authorize_url()).expect("url");
    let (_, scopes) = url
        .query_pairs()
        .find(|(name, _)| name == "user_scope")
        .expect("user_scope");
    assert_eq!(
        scopes.split(',').collect::<Vec<_>>(),
        [
            "groups:read",
            "groups:history",
            "groups:write",
            "im:read",
            "im:history",
            "im:write",
            "mpim:read",
            "mpim:history",
            "mpim:write",
            "chat:write",
            "users:read",
            "reactions:write",
        ]
    );
}
