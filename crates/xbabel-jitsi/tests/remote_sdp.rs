//! Jingle -> remote SDP as pure functions: the Unified Plan explode (one recv m-line per remote
//! source, mids never reused), `source-add` / `source-remove`, and bridge source maps.

use xbabel_jitsi::remote_sdp::RemoteSdp;
use xbabel_jitsi::sources::expand_json_sources;
use xbabel_jitsi::xml::Elem;

const SESSION_INITIATE: &str = include_str!("fixtures/session-initiate.xml");

fn offer() -> Elem {
    let iq = Elem::parse(SESSION_INITIATE).unwrap();
    let mut jingle = iq.child("jingle").unwrap().clone();
    expand_json_sources(&mut jingle);
    jingle
}

/// One m-line section: (media, mid, direction, port, ssrcs).
#[derive(Debug, PartialEq, Eq)]
struct Section {
    media: String,
    mid: String,
    dir: String,
    port: String,
    ssrcs: Vec<String>,
}

fn sections(sdp: &str) -> Vec<Section> {
    sdp.split("\r\nm=")
        .skip(1)
        .map(|body| {
            let lines: Vec<&str> = body.split("\r\n").collect();
            let head: Vec<&str> = lines[0].split(' ').collect();
            let value = |prefix: &str| {
                lines
                    .iter()
                    .find_map(|l| l.strip_prefix(prefix))
                    .unwrap_or("")
                    .to_string()
            };
            let dir = ["sendrecv", "sendonly", "recvonly", "inactive"]
                .into_iter()
                .find(|d| lines.contains(&format!("a={d}").as_str()))
                .unwrap_or("")
                .to_string();
            let mut ssrcs: Vec<String> = lines
                .iter()
                .filter_map(|l| l.strip_prefix("a=ssrc:"))
                .map(|l| l.split(' ').next().unwrap().to_string())
                .collect();
            ssrcs.dedup();
            Section {
                media: head[0].to_string(),
                mid: value("a=mid:"),
                dir,
                port: head[1].to_string(),
                ssrcs,
            }
        })
        .collect()
}

fn source_change(action: &str, media: &str, ssrc: &str, owner: &str) -> Elem {
    Elem::parse(&format!(
        r#"<jingle xmlns="urn:xmpp:jingle:1" action="{action}"><content name="{media}"><description xmlns="urn:xmpp:jingle:apps:rtp:1" media="{media}"><source xmlns="urn:xmpp:jingle:apps:rtp:ssma:0" ssrc="{ssrc}" name="{owner}-a0"><parameter name="msid" value="{owner}-audio-0 {owner}-audio-0"/><ssrc-info xmlns="http://jitsi.org/jitmeet" owner="{owner}"/></source></description></content></jingle>"#
    ))
    .unwrap()
}

#[test]
fn offer_explodes_one_recv_m_line_per_remote_source() {
    let mut sdp = RemoteSdp::from_offer(&offer());

    let got: Vec<(String, String, String, Vec<String>)> = sections(&sdp.render())
        .into_iter()
        .map(|s| (s.media, s.mid, s.dir, s.ssrcs))
        .collect();

    let s = |x: &str| x.to_string();
    assert_eq!(
        got,
        vec![
            (s("audio"), s("0"), s("sendrecv"), vec![s("3002")]),
            (s("audio"), s("1"), s("sendonly"), vec![s("2002")]),
            (s("video"), s("2"), s("sendrecv"), vec![s("3001")]),
            (s("application"), s("3"), s(""), vec![]),
        ]
    );
}

#[test]
fn source_add_appends_a_sendonly_m_line_with_the_next_mid() {
    let mut sdp = RemoteSdp::from_offer(&offer());

    let added = sdp.add_from_jingle(&source_change("source-add", "audio", "5005", "c9d8e7f6"));

    let last = sections(&sdp.render()).pop().unwrap();
    assert_eq!(added, 1);
    assert_eq!(
        (last.media.as_str(), last.mid.as_str(), last.dir.as_str()),
        ("audio", "4", "sendonly")
    );
    assert_eq!(last.ssrcs, vec!["5005".to_string()]);
}

#[test]
fn source_remove_rejects_its_m_line_and_its_mid_is_not_reused() {
    let mut sdp = RemoteSdp::from_offer(&offer());

    sdp.remove_from_jingle(&source_change("source-remove", "audio", "2002", "b1c2d3e4"));
    sdp.add_from_jingle(&source_change("source-add", "audio", "6006", "d0e1f2a3"));

    let all = sections(&sdp.render());
    let removed = &all[1];
    assert_eq!(
        (
            removed.mid.as_str(),
            removed.port.as_str(),
            removed.dir.as_str()
        ),
        ("1", "0", "inactive")
    );
    assert!(removed.ssrcs.is_empty());
    let last = all.last().unwrap();
    assert_eq!(
        (last.mid.as_str(), last.ssrcs.clone()),
        ("4", vec!["6006".to_string()])
    );
}

fn bridge_message(json: &str) -> serde_json::Value {
    serde_json::from_str(json).unwrap()
}

#[test]
fn audio_sources_map_adds_one_audio_m_line_per_mapped_source() {
    let mut sdp = RemoteSdp::from_offer(&offer());

    let added = sdp.apply_source_map(&bridge_message(
        r#"{"colibriClass":"AudioSourcesMap","mappedSources":[{"source":"b1c2d3e4-a0","owner":"b1c2d3e4","ssrc":7001}]}"#,
    ));

    let rendered = sdp.render();
    let last = sections(&rendered).pop().unwrap();
    assert_eq!(added, 1);
    assert_eq!(
        (last.media.as_str(), last.mid.as_str(), last.dir.as_str()),
        ("audio", "4", "sendonly")
    );
    assert_eq!(last.ssrcs, vec!["7001".to_string()]);
    assert!(rendered.contains("a=ssrc:7001 msid:remote-audio-1 remote-audio-1\r\n"));
}

#[test]
fn video_sources_map_groups_the_rtx_ssrc_with_its_video_ssrc() {
    let mut sdp = RemoteSdp::from_offer(&offer());

    sdp.apply_source_map(&bridge_message(
        r#"{"colibriClass":"VideoSourcesMap","mappedSources":[{"source":"b1c2d3e4-v0","owner":"b1c2d3e4","ssrc":8001,"rtx":"8002","videoType":"CAMERA"}]}"#,
    ));

    let rendered = sdp.render();
    let last = sections(&rendered).pop().unwrap();
    assert_eq!((last.media.as_str(), last.mid.as_str()), ("video", "4"));
    assert_eq!(last.ssrcs, vec!["8001".to_string(), "8002".to_string()]);
    assert!(rendered.contains("a=ssrc-group:FID 8001 8002\r\n"));
}

#[test]
fn a_source_map_entry_already_mapped_adds_no_m_line() {
    let mut sdp = RemoteSdp::from_offer(&offer());
    let map = bridge_message(
        r#"{"colibriClass":"AudioSourcesMap","mappedSources":[{"source":"b1c2d3e4-a0","owner":"b1c2d3e4","ssrc":7001}]}"#,
    );
    sdp.apply_source_map(&map);

    let again = sdp.apply_source_map(&map);

    assert_eq!(again, 0);
    assert_eq!(sections(&sdp.render()).len(), 5);
}

#[test]
fn a_source_add_video_m_line_belongs_to_the_owner_endpoint() {
    let mut sdp = RemoteSdp::from_offer(&offer());

    sdp.add_from_jingle(&source_change(
        "source-add",
        "video",
        "5005",
        "xbabeltest@muc.meet.jitsi/c9d8e7f6",
    ));

    assert_eq!(sdp.owner_of_mid("4"), Some("c9d8e7f6"));
}

#[test]
fn a_rewritten_ssrc_moves_its_m_line_to_the_new_owner() {
    let mut sdp = RemoteSdp::from_offer(&offer());
    sdp.apply_source_map(&bridge_message(
        r#"{"colibriClass":"VideoSourcesMap","mappedSources":[{"source":"b1c2d3e4-v0","owner":"b1c2d3e4","ssrc":8001,"rtx":8002}]}"#,
    ));

    sdp.apply_source_map(&bridge_message(
        r#"{"colibriClass":"VideoSourcesMap","mappedSources":[{"source":"c9d8e7f6-v0","owner":"c9d8e7f6","ssrc":8001,"rtx":8002}]}"#,
    ));

    assert_eq!(sdp.owner_of_mid("4"), Some("c9d8e7f6"));
}
