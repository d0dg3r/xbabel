//! Local answer SDP -> `<jingle action="session-accept">` children, as LJM `SDP.toJingle`
//! (JVB, not P2P). Local sources are named the Jitsi way: `<endpoint>-a0` / `<endpoint>-v0`.

use crate::ns;
use crate::xml::B;

/// The `<group>` and `<content>` children of a `session-accept` for `sdp`.
pub fn answer_to_jingle(sdp: &str, endpoint: &str) -> String {
    let mut group = B::new("group")
        .a("xmlns", ns::GROUPING)
        .a("semantics", "BUNDLE");
    for n in ["audio", "video", "data"] {
        group = group.c(B::new("content").a("name", n));
    }
    let mut xml = group.s();
    let mut done: Vec<&'static str> = vec![];
    for section in sdp.split("\r\nm=").skip(1) {
        let section = format!("m={section}");
        let lines: Vec<&str> = section.lines().collect();
        let kind: &'static str = match lines[0].trim_start_matches("m=").split(' ').next() {
            Some("application") => "data",
            Some("audio") => "audio",
            _ => "video",
        };
        // Extra recv-only m-lines of the same kind carry no local sources.
        if done.contains(&kind) {
            continue;
        }
        done.push(kind);
        xml += &content(&lines, kind, endpoint).s();
    }
    xml
}

struct Lines<'a>(&'a [&'a str]);

impl<'a> Lines<'a> {
    fn find(&self, prefix: &str) -> Option<&'a str> {
        self.0.iter().find_map(|l| l.strip_prefix(prefix))
    }

    fn all(&self, prefix: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.0.iter().filter_map(move |l| l.strip_prefix(prefix))
    }

    fn has(&self, line: &str) -> bool {
        self.0.contains(&line)
    }
}

fn content(lines: &[&str], kind: &str, endpoint: &str) -> B {
    let l = Lines(lines);
    let senders = if l.has("a=sendrecv") {
        "both"
    } else if l.has("a=sendonly") {
        "initiator"
    } else if l.has("a=recvonly") {
        "responder"
    } else {
        "none"
    };
    let mut content = B::new("content")
        .a("creator", "responder")
        .a("name", kind)
        .a("senders", senders);
    if kind != "data" {
        let payloads: Vec<&str> = lines[0].split(' ').skip(3).collect();
        content = content.c(description(&l, kind, &payloads, endpoint));
    }
    content.c(transport(&l))
}

fn description(l: &Lines, kind: &str, payloads: &[&str], endpoint: &str) -> B {
    let mut desc = B::new("description").a("xmlns", ns::RTP).a("media", kind);
    for pt in payloads {
        if let Some(p) = payload_type(l, pt) {
            desc = desc.c(p);
        }
    }
    let mut seen: Vec<&str> = vec![];
    for line in l.all("a=ssrc:") {
        let ssrc = line.split(' ').next().unwrap_or(line);
        if seen.contains(&ssrc) {
            continue;
        }
        seen.push(ssrc);
        let suffix = if kind == "audio" { "a0" } else { "v0" };
        let mut src = B::new("source")
            .a("xmlns", ns::SSMA)
            .a("ssrc", ssrc)
            .a("name", format!("{endpoint}-{suffix}"));
        if kind == "video" {
            src = src.a("videoType", "camera");
        }
        let msid = l
            .all("a=ssrc:")
            .find_map(|x| x.strip_prefix(&format!("{ssrc} msid:")))
            .or_else(|| l.find("a=msid:"));
        if let Some(m) = msid {
            src = src.c(B::new("parameter").a("name", "msid").a("value", m));
        }
        desc = desc.c(src);
    }
    for g in l.all("a=ssrc-group:") {
        let mut it = g.split(' ');
        let mut e = B::new("ssrc-group")
            .a("xmlns", ns::SSMA)
            .a("semantics", it.next().unwrap_or(""));
        for s in it {
            e = e.c(B::new("source").a("ssrc", s));
        }
        desc = desc.c(e);
    }
    if l.has("a=rtcp-mux") {
        desc = desc.c(B::new("rtcp-mux"));
    }
    for ext in l.all("a=extmap:") {
        let (id, uri) = ext.split_once(' ').unwrap_or((ext, ""));
        let id = id.split('/').next().unwrap_or(id);
        let uri = uri.split(' ').next().unwrap_or(uri);
        desc = desc.c(B::new("rtp-hdrext")
            .a("xmlns", ns::HDREXT)
            .a("id", id)
            .a("uri", uri));
    }
    if l.has("a=extmap-allow-mixed") {
        desc = desc.c(B::new("extmap-allow-mixed").a("xmlns", ns::HDREXT));
    }
    desc
}

fn payload_type(l: &Lines, pt: &str) -> Option<B> {
    let map = l.find(&format!("a=rtpmap:{pt} "))?;
    let parts: Vec<&str> = map.split('/').collect();
    let mut p = B::new("payload-type").a("id", pt).a("name", parts[0]);
    if let Some(c) = parts.get(1) {
        p = p.a("clockrate", *c);
    }
    if let Some(ch) = parts.get(2) {
        p = p.a("channels", *ch);
    }
    if let Some(f) = l.find(&format!("a=fmtp:{pt} ")) {
        for kv in f.split(';') {
            let (k, v) = kv.split_once('=').unwrap_or(("", kv));
            p = p.c(B::new("parameter").a("name", k.trim()).a("value", v.trim()));
        }
    }
    let prefix = format!("{pt} ");
    for fb in l.all("a=rtcp-fb:").filter(|x| x.starts_with(&prefix)) {
        let mut it = fb.split(' ').skip(1);
        let mut e = B::new("rtcp-fb")
            .a("xmlns", ns::RTCP_FB)
            .a("type", it.next().unwrap_or(""));
        if let Some(st) = it.next() {
            e = e.a("subtype", st);
        }
        p = p.c(e);
    }
    Some(p)
}

fn transport(l: &Lines) -> B {
    let mut tr = B::new("transport")
        .a("xmlns", ns::ICE_UDP)
        .opt("ufrag", l.find("a=ice-ufrag:"))
        .opt("pwd", l.find("a=ice-pwd:"));
    if let Some(port) = l.find("a=sctp-port:") {
        tr = tr.c(B::new("sctpmap")
            .a("xmlns", ns::DTLS_SCTP)
            .a("number", port)
            .a("protocol", "webrtc-datachannel")
            .a("streams", "0"));
    }
    if let Some((hash, value)) = l.find("a=fingerprint:").and_then(|f| f.split_once(' ')) {
        tr = tr.c(B::new("fingerprint")
            .a("xmlns", ns::DTLS)
            .a("hash", hash)
            .opt("setup", l.find("a=setup:"))
            .t(value));
    }
    for (i, c) in l.all("a=candidate:").enumerate() {
        if let Some(e) = candidate(c, i) {
            tr = tr.c(e);
        }
    }
    tr
}

fn candidate(line: &str, i: usize) -> Option<B> {
    let p: Vec<&str> = line.split(' ').collect();
    if p.len() < 8 {
        return None;
    }
    let mut e = B::new("candidate")
        .a("foundation", p[0])
        .a("component", p[1])
        .a("protocol", p[2].to_lowercase())
        .a("priority", p[3])
        .a("ip", p[4])
        .a("port", p[5])
        .a("type", p[7])
        .a("generation", "0")
        .a("network", "1")
        .a("id", format!("c{i}"));
    for kv in p[8..].chunks(2) {
        if let [k, v] = kv {
            match *k {
                "raddr" => e = e.a("rel-addr", *v),
                "rport" => e = e.a("rel-port", *v),
                "tcptype" => e = e.a("tcptype", *v),
                _ => {}
            }
        }
    }
    Some(e)
}
