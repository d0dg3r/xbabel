//! `<json-message>` sources from Jicofo expand into Jingle `<source>` children (LJM `expandSourcesFromJson`).

use xbabel_jitsi::sources::expand_json_sources;
use xbabel_jitsi::xml::Elem;

fn source_add(json: &str) -> Elem {
    Elem::parse(&format!(
        r#"<jingle xmlns="urn:xmpp:jingle:1" action="source-add"><json-message xmlns="http://jitsi.org/jitmeet">{json}</json-message></jingle>"#
    ))
    .unwrap()
}

fn sources_of<'a>(jingle: &'a Elem, media: &str) -> Vec<(&'a str, &'a str, &'a str)> {
    jingle
        .all("content")
        .filter(|c| c.a("name") == media)
        .flat_map(|c| c.child("description").into_iter())
        .flat_map(|d| d.all("source"))
        .map(|s| {
            let owner = s.child("ssrc-info").map(|i| i.a("owner")).unwrap_or("");
            (s.a("ssrc"), s.a("name"), owner)
        })
        .collect()
}

#[test]
fn json_audio_source_becomes_an_audio_content_source_with_its_owner() {
    let mut jingle = source_add(
        r#"{"sources":{"b1c2d3e4":[[],[],[{"s":2002,"n":"b1c2d3e4-a0","m":"b1c2d3e4-audio-0"}],[]]}}"#,
    );

    expand_json_sources(&mut jingle);

    assert_eq!(
        sources_of(&jingle, "audio"),
        vec![("2002", "b1c2d3e4-a0", "b1c2d3e4")]
    );
    assert!(sources_of(&jingle, "video").is_empty());
}

#[test]
fn json_video_sources_keep_their_camera_type_and_fid_group() {
    let mut jingle = source_add(
        r#"{"sources":{"b1c2d3e4":[[{"s":4001,"n":"b1c2d3e4-v0"},{"s":4002,"n":"b1c2d3e4-v0"}],[["f",4001,4002]],[],[]]}}"#,
    );

    expand_json_sources(&mut jingle);

    let desc = jingle
        .all("content")
        .find(|c| c.a("name") == "video")
        .and_then(|c| c.child("description"))
        .expect("video description");
    let types: Vec<&str> = desc.all("source").map(|s| s.a("videoType")).collect();
    assert_eq!(types, vec!["camera", "camera"]);
    let group = desc.child("ssrc-group").expect("ssrc-group");
    assert_eq!(group.a("semantics"), "FID");
    let members: Vec<&str> = group.all("source").map(|s| s.a("ssrc")).collect();
    assert_eq!(members, vec!["4001", "4002"]);
}
