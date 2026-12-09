//! LJM `expandSourcesFromJson`: Jicofo's compact `<json-message>` sources become Jingle
//! `<source>` / `<ssrc-group>` children.
//!
//! The JSON is `{"sources":{owner:[videoSources, videoGroups, audioSources, audioGroups]}}`.

use serde_json::Value;

use crate::ns;
use crate::xml::Elem;

/// Expand the `<json-message>` of a Jingle element in place. Without one, nothing changes.
pub fn expand_json_sources(jingle: &mut Elem) {
    let Some(text) = jingle.child("json-message").map(|m| m.text.clone()) else {
        return;
    };
    let Ok(json) = serde_json::from_str::<Value>(&text) else {
        return;
    };
    let Some(owners) = json["sources"].as_object() else {
        return;
    };
    for (owner, lists) in owners {
        let pick = |i: usize| -> Vec<Value> {
            lists
                .get(i)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        for (media, srcs, groups) in [("video", pick(0), pick(1)), ("audio", pick(2), pick(3))] {
            if srcs.is_empty() && groups.is_empty() {
                continue;
            }
            let desc = description_for(jingle, media);
            for s in &srcs {
                desc.children.push(source_elem(media, owner, s));
            }
            desc.children.extend(groups.iter().filter_map(group_elem));
        }
    }
}

fn description_for<'a>(jingle: &'a mut Elem, media: &str) -> &'a mut Elem {
    let ci = match jingle
        .children
        .iter()
        .position(|c| c.name == "content" && c.a("name") == media)
    {
        Some(i) => i,
        None => {
            jingle
                .children
                .push(Elem::new("content", ns::JINGLE, &[("name", media)]));
            jingle.children.len() - 1
        }
    };
    let content = &mut jingle.children[ci];
    let di = match content
        .children
        .iter()
        .position(|c| c.name == "description")
    {
        Some(i) => i,
        None => {
            content
                .children
                .push(Elem::new("description", ns::RTP, &[("media", media)]));
            content.children.len() - 1
        }
    };
    &mut content.children[di]
}

fn ssrc_text(v: &Value) -> String {
    v.as_u64()
        .map(|x| x.to_string())
        .or_else(|| v.as_str().map(String::from))
        .unwrap_or_default()
}

fn source_elem(media: &str, owner: &str, s: &Value) -> Elem {
    let ssrc = ssrc_text(&s["s"]);
    let mut src = Elem::new(
        "source",
        ns::SSMA,
        &[("ssrc", &ssrc), ("name", s["n"].as_str().unwrap_or(""))],
    );
    if media == "video" {
        let video_type = if s["v"].is_null() {
            "camera"
        } else {
            "desktop"
        };
        src.attrs.push(("videoType".into(), video_type.into()));
    }
    if let Some(msid) = s["m"].as_str() {
        src.children.push(Elem::new(
            "parameter",
            "",
            &[("name", "msid"), ("value", msid)],
        ));
    }
    src.children
        .push(Elem::new("ssrc-info", ns::JITMEET, &[("owner", owner)]));
    src
}

fn group_elem(g: &Value) -> Option<Elem> {
    let g = g.as_array()?;
    let semantics = match g.first().and_then(Value::as_str) {
        Some("f") => "FID",
        Some("s") => "SIM",
        _ => return None,
    };
    let mut group = Elem::new("ssrc-group", ns::SSMA, &[("semantics", semantics)]);
    for x in &g[1..] {
        group
            .children
            .push(Elem::new("source", ns::SSMA, &[("ssrc", &ssrc_text(x))]));
    }
    Some(group)
}
