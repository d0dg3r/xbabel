//! Jingle -> remote SDP, modelled on lib-jitsi-meet `SDP.ts` (fromJingle / jingle2media /
//! updateRemoteSources). Unified Plan: one recv m-line per remote source, mids never reused.

use crate::ns;
use crate::xml::Elem;

#[derive(Debug, Clone)]
struct Src {
    ssrc: u32,
    params: Vec<(String, String)>,
    /// The endpoint id of the **Participant** sending it (`ssrc-info` or the source map owner).
    owner: Option<String>,
}

#[derive(Debug, Clone)]
struct Group {
    semantics: String,
    ssrcs: Vec<u32>,
}

/// Session-level lines of one offered content, reused by every m-line of that media.
#[derive(Debug)]
struct Template {
    media: String,
    fmt: String,
    body: String,
}

/// One m-line: a template plus the remote sources it carries.
#[derive(Debug)]
struct Slot {
    template: usize,
    dir: &'static str,
    srcs: Vec<Src>,
    groups: Vec<Group>,
    rejected: bool,
}

/// The remote description the local peer connection answers, kept across renegotiations.
#[derive(Debug)]
pub struct RemoteSdp {
    templates: Vec<Template>,
    slots: Vec<Slot>,
    version: u64,
    /// Sources added from bridge source maps, for unique stream ids.
    mapped: u32,
}

fn senders_dir(s: &str) -> &'static str {
    match s {
        "initiator" => "sendonly",
        "responder" => "recvonly",
        "none" => "inactive",
        _ => "sendrecv",
    }
}

fn candidate_line(c: &Elem) -> String {
    let mut l = format!(
        "a=candidate:{} {} {} {} {} {} typ {}",
        c.a("foundation"),
        c.a("component"),
        c.a("protocol").to_lowercase(),
        c.a("priority"),
        c.a("ip"),
        c.a("port"),
        c.a("type")
    );
    if let (Some(ra), Some(rp)) = (c.attr("rel-addr"), c.attr("rel-port")) {
        l += &format!(" raddr {ra} rport {rp}");
    }
    if let Some(t) = c.attr("tcptype") {
        l += &format!(" tcptype {t}");
    }
    l += &format!(" generation {}\r\n", c.attr("generation").unwrap_or("0"));
    l
}

fn fb_lines(e: &Elem, pt: &str) -> String {
    let mut s = String::new();
    if let Some(t) = e.child_ns("rtcp-fb-trr-int", ns::RTCP_FB) {
        s += &format!("a=rtcp-fb:* trr-int {}\r\n", t.attr("value").unwrap_or("0"));
    }
    for fb in e
        .children
        .iter()
        .filter(|c| c.name == "rtcp-fb" && c.ns == ns::RTCP_FB)
    {
        s += &format!("a=rtcp-fb:{pt} {}", fb.a("type"));
        if let Some(st) = fb.attr("subtype") {
            s += &format!(" {st}");
        }
        s += "\r\n";
    }
    s
}

fn parse_sources(desc: &Elem) -> (Vec<Src>, Vec<Group>) {
    let srcs = desc
        .children
        .iter()
        .filter(|c| c.name == "source" && c.ns == ns::SSMA)
        .filter_map(|s| {
            let ssrc = s.a("ssrc").parse::<u32>().ok()?;
            let params = s
                .all("parameter")
                .map(|p| (p.a("name").to_string(), p.a("value").to_string()))
                .collect();
            let owner = s
                .child_ns("ssrc-info", ns::JITMEET)
                .map(|i| endpoint_of(i.a("owner")))
                .filter(|o| !o.is_empty());
            Some(Src {
                ssrc,
                params,
                owner,
            })
        })
        .collect();
    let groups = desc
        .children
        .iter()
        .filter(|c| c.name == "ssrc-group" && c.ns == ns::SSMA)
        .map(|g| Group {
            semantics: g.a("semantics").to_string(),
            ssrcs: g
                .all("source")
                .filter_map(|s| s.a("ssrc").parse().ok())
                .collect(),
        })
        .collect();
    (srcs, groups)
}

/// `room@muc/abcd1234` or a bare `abcd1234` -> `abcd1234`.
fn endpoint_of(owner: &str) -> String {
    owner.rsplit('/').next().unwrap_or(owner).to_string()
}

/// A bridge-mixed source (`mixedmslabel`) is not a **Participant**'s own source.
fn is_user(s: &Src) -> bool {
    !s.params.iter().any(|(_, v)| v.contains("mixedmslabel"))
}

/// Group sources into clusters (a source plus its FID/SIM partners), non-user first as LJM does.
fn clusters(srcs: Vec<Src>, groups: &[Group]) -> Vec<(Vec<Src>, Vec<Group>)> {
    let mut ordered: Vec<&Src> = srcs.iter().filter(|s| !is_user(s)).collect();
    ordered.extend(srcs.iter().filter(|s| is_user(s)));
    let mut placed: Vec<u32> = vec![];
    let mut out = vec![];
    for s in ordered {
        if placed.contains(&s.ssrc) {
            continue;
        }
        let gs: Vec<Group> = groups
            .iter()
            .filter(|g| g.ssrcs.contains(&s.ssrc))
            .cloned()
            .collect();
        let mut members: Vec<u32> = vec![s.ssrc];
        for x in gs.iter().flat_map(|g| g.ssrcs.iter()) {
            if !members.contains(x) {
                members.push(*x);
            }
        }
        let cluster: Vec<Src> = members
            .iter()
            .filter_map(|m| srcs.iter().find(|x| x.ssrc == *m).cloned())
            .collect();
        placed.extend(&members);
        out.push((cluster, gs));
    }
    out
}

fn template_for(content: &Elem) -> Template {
    let desc = content.child("description");
    let transport = content.child_ns("transport", ns::ICE_UDP);
    let sctp = transport.and_then(|t| t.child_ns("sctpmap", ns::DTLS_SCTP));
    let (media, fmt) = match (sctp, desc) {
        (Some(_), _) | (None, None) => {
            ("application".to_string(), "webrtc-datachannel".to_string())
        }
        (None, Some(d)) => {
            let fmt: Vec<&str> = d.all("payload-type").map(|p| p.a("id")).collect();
            (d.a("media").to_string(), fmt.join(" "))
        }
    };
    let mut body = String::from("c=IN IP4 0.0.0.0\r\n");
    match sctp {
        Some(s) => {
            body += &format!(
                "a=sctp-port:{}\r\na=max-message-size:262144\r\n",
                s.a("number")
            )
        }
        None => body += "a=rtcp:1 IN IP4 0.0.0.0\r\n",
    }
    if let Some(t) = transport {
        if let Some(u) = t.attr("ufrag") {
            body += &format!("a=ice-ufrag:{u}\r\n");
        }
        if let Some(p) = t.attr("pwd") {
            body += &format!("a=ice-pwd:{p}\r\n");
        }
        for fp in t.all("fingerprint") {
            body += &format!("a=fingerprint:{} {}\r\n", fp.a("hash"), fp.text.trim());
            if let Some(setup) = fp.attr("setup") {
                body += &format!("a=setup:{setup}\r\n");
            }
        }
        for c in t.all("candidate") {
            body += &candidate_line(c);
        }
    }
    if let Some(d) = desc {
        body += &rtp_lines(d);
    }
    Template { media, fmt, body }
}

fn rtp_lines(d: &Elem) -> String {
    let mut body = String::new();
    if d.child("rtcp-mux").is_some() {
        body += "a=rtcp-mux\r\n";
    }
    for pt in d.all("payload-type") {
        let id = pt.a("id");
        body += &format!("a=rtpmap:{id} {}/{}", pt.a("name"), pt.a("clockrate"));
        if let Some(ch) = pt.attr("channels").filter(|c| *c != "1") {
            body += &format!("/{ch}");
        }
        body += "\r\n";
        let params: Vec<String> = pt
            .all("parameter")
            .map(|p| match p.a("name") {
                "" => p.a("value").to_string(),
                n => format!("{n}={}", p.a("value")),
            })
            .collect();
        if !params.is_empty() {
            body += &format!("a=fmtp:{id} {}\r\n", params.join(";"));
        }
        body += &fb_lines(pt, id);
    }
    body += &fb_lines(d, "*");
    for h in d
        .children
        .iter()
        .filter(|c| c.name == "rtp-hdrext" && c.ns == ns::HDREXT)
    {
        body += &format!("a=extmap:{} {}\r\n", h.a("id"), h.a("uri"));
    }
    if d.child_ns("extmap-allow-mixed", ns::HDREXT).is_some() {
        body += "a=extmap-allow-mixed\r\n";
    }
    body
}

impl RemoteSdp {
    /// The remote offer of a focus `session-initiate` (JSON sources already expanded).
    pub fn from_offer(jingle: &Elem) -> RemoteSdp {
        let mut sdp = RemoteSdp {
            templates: vec![],
            slots: vec![],
            version: 2,
            mapped: 0,
        };
        for content in jingle.all("content") {
            let template = sdp.templates.len();
            sdp.templates.push(template_for(content));
            let base_dir = senders_dir(content.a("senders"));
            let (srcs, groups) = content
                .child("description")
                .map(parse_sources)
                .unwrap_or_default();
            if srcs.is_empty() {
                sdp.slots.push(Slot {
                    template,
                    dir: base_dir,
                    srcs: vec![],
                    groups: vec![],
                    rejected: false,
                });
                continue;
            }
            for (i, (srcs, groups)) in clusters(srcs, &groups).into_iter().enumerate() {
                let dir = if i == 0 { "sendrecv" } else { "sendonly" };
                sdp.slots.push(Slot {
                    template,
                    dir,
                    srcs,
                    groups,
                    rejected: false,
                });
            }
        }
        sdp
    }

    fn template_of(&self, media: &str) -> Option<usize> {
        self.templates.iter().position(|t| t.media == media)
    }

    fn has_ssrc(&self, ssrc: u32) -> bool {
        self.slots
            .iter()
            .any(|s| !s.rejected && s.srcs.iter().any(|x| x.ssrc == ssrc))
    }

    /// Jingle `source-add` (no SSRC rewriting). Returns how many m-lines were added.
    pub fn add_from_jingle(&mut self, jingle: &Elem) -> usize {
        let mut added = 0;
        for content in jingle.all("content") {
            let Some(d) = content.child("description") else {
                continue;
            };
            let Some(template) = self.template_of(d.a("media")) else {
                continue;
            };
            let (srcs, groups) = parse_sources(d);
            for (srcs, groups) in clusters(srcs, &groups) {
                if srcs.iter().any(|s| self.has_ssrc(s.ssrc)) {
                    continue;
                }
                self.slots.push(Slot {
                    template,
                    dir: "sendonly",
                    srcs,
                    groups,
                    rejected: false,
                });
                added += 1;
            }
        }
        added
    }

    /// Jingle `source-remove`: the m-line of each removed source is rejected, its mid stays taken.
    /// Returns how many m-lines were rejected.
    pub fn remove_from_jingle(&mut self, jingle: &Elem) -> usize {
        let gone: Vec<u32> = jingle
            .all("content")
            .filter_map(|c| c.child("description"))
            .flat_map(|d| parse_sources(d).0)
            .map(|s| s.ssrc)
            .collect();
        let mut rejected = 0;
        for slot in self
            .slots
            .iter_mut()
            .filter(|s| s.dir == "sendonly" && !s.rejected)
        {
            if slot.srcs.iter().any(|s| gone.contains(&s.ssrc)) {
                slot.rejected = true;
                rejected += 1;
            }
        }
        rejected
    }

    /// Bridge `AudioSourcesMap` / `VideoSourcesMap` (SSRC rewriting), as LJM
    /// `JingleSessionPC.processSourceMap`. Returns how many m-lines were added.
    pub fn apply_source_map(&mut self, message: &serde_json::Value) -> usize {
        let media = match message["colibriClass"].as_str() {
            Some("AudioSourcesMap") => "audio",
            Some("VideoSourcesMap") => "video",
            _ => return 0,
        };
        let num = |v: &serde_json::Value| {
            v.as_u64()
                .or_else(|| v.as_str().and_then(|r| r.parse().ok()))
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| *n > 0)
        };
        let mut added = 0;
        for src in message["mappedSources"].as_array().into_iter().flatten() {
            let Some(ssrc) = num(&src["ssrc"]) else {
                continue;
            };
            let rtx = if media == "video" {
                num(&src["rtx"])
            } else {
                None
            };
            let owner = src["owner"].as_str().filter(|o| !o.is_empty());
            if self.add_mapped(media, ssrc, rtx) {
                added += 1;
            }
            // With SSRC rewriting the bridge hands an SSRC to another owner without a new m-line.
            self.set_owner(ssrc, owner);
        }
        added
    }

    fn set_owner(&mut self, ssrc: u32, owner: Option<&str>) {
        let live = self.slots.iter_mut().filter(|s| !s.rejected);
        for src in live.flat_map(|s| s.srcs.iter_mut()) {
            if src.ssrc == ssrc {
                src.owner = owner.map(String::from);
            }
        }
    }

    fn add_mapped(&mut self, media: &str, ssrc: u32, rtx: Option<u32>) -> bool {
        if self.has_ssrc(ssrc) {
            return false;
        }
        let Some(template) = self.template_of(media) else {
            return false;
        };
        self.mapped += 1;
        let n = self.mapped;
        let msid = format!("remote-{media}-{n} remote-{media}-{n}");
        let mk = |ssrc| Src {
            ssrc,
            params: vec![("msid".into(), msid.clone())],
            owner: None,
        };
        let mut srcs = vec![mk(ssrc)];
        let mut groups = vec![];
        if let Some(r) = rtx {
            srcs.push(mk(r));
            groups.push(Group {
                semantics: "FID".into(),
                ssrcs: vec![ssrc, r],
            });
        }
        self.slots.push(Slot {
            template,
            dir: "sendonly",
            srcs,
            groups,
            rejected: false,
        });
        true
    }

    /// The endpoint id of the **Participant** whose source the m-line `mid` carries.
    pub fn owner_of_mid(&self, mid: &str) -> Option<&str> {
        let slot = self.slots.get(mid.parse::<usize>().ok()?)?;
        if slot.rejected {
            return None;
        }
        slot.srcs.iter().find_map(|s| s.owner.as_deref())
    }

    /// The SDP text of the current state. Each call bumps the session version.
    pub fn render(&mut self) -> String {
        self.version += 1;
        let mids: Vec<String> = (0..self.slots.len()).map(|i| i.to_string()).collect();
        let mut s = format!(
            "v=0\r\no=- 1923518516 {} IN IP4 0.0.0.0\r\ns=-\r\nt=0 0\r\na=msid-semantic: WMS *\r\na=group:BUNDLE {}\r\n",
            self.version,
            mids.join(" ")
        );
        for (i, slot) in self.slots.iter().enumerate() {
            s += &self.render_slot(i, slot);
        }
        s
    }

    fn render_slot(&self, mid: usize, slot: &Slot) -> String {
        let t = &self.templates[slot.template];
        let port = if slot.rejected { 0 } else { 9 };
        let mut s = if t.media == "application" {
            format!("m=application {port} UDP/DTLS/SCTP webrtc-datachannel\r\n")
        } else {
            format!("m={} {port} UDP/TLS/RTP/SAVPF {}\r\n", t.media, t.fmt)
        };
        s += &t.body;
        if t.media != "application" {
            s += &format!(
                "a={}\r\n",
                if slot.rejected { "inactive" } else { slot.dir }
            );
        }
        s += &format!("a=mid:{mid}\r\n");
        if slot.rejected {
            return s;
        }
        for g in &slot.groups {
            let ids: Vec<String> = g.ssrcs.iter().map(|x| x.to_string()).collect();
            s += &format!("a=ssrc-group:{} {}\r\n", g.semantics, ids.join(" "));
        }
        let mut user_msid = None;
        for src in &slot.srcs {
            for (k, v) in &src.params {
                if v.is_empty() {
                    s += &format!("a=ssrc:{} {k}\r\n", src.ssrc);
                } else {
                    s += &format!("a=ssrc:{} {k}:{v}\r\n", src.ssrc);
                }
                if k == "msid" && is_user(src) {
                    user_msid = Some(v.clone());
                }
            }
        }
        if let Some(m) = user_msid {
            s += &format!("a=msid:{m}\r\n");
        }
        s
    }
}
