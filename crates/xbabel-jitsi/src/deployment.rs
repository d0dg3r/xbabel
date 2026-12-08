//! The Jitsi deployment behind a meeting URL, read from its `config.js`.
//!
//! `config.js` is JavaScript. Both shapes in the wild are read: the object literal of
//! jitsi-meet (`hosts: { domain: 'meet.jit.si' }`) and the assignments of docker-jitsi-meet
//! (`config.hosts.domain = 'meet.jitsi';`). A value is a `+` chain of string literals; any
//! identifier in it (`subdir`, `subdomain`) counts as empty, which is its value at the root.

use url::Url;

/// Where and how to reach one Jitsi room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deployment {
    /// Domain for the SASL ANONYMOUS login (`hosts.anonymousdomain`, else `hosts.domain`).
    pub login_domain: String,
    pub muc: String,
    pub focus: String,
    /// XMPP WebSocket URL, with `?room=<room>` as jitsi-meet sends it.
    pub websocket: String,
    pub room: String,
}

impl Deployment {
    pub fn room_jid(&self) -> String {
        format!("{}@{}", self.room, self.muc)
    }
}

/// `<scheme>://<host>[:port]` of a meeting URL, where `config.js` lives.
pub fn origin(meeting_url: &str) -> Option<String> {
    let url = Url::parse(meeting_url).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    Some(url.origin().ascii_serialization())
}

/// The deployment for `meeting_url`, or `None` when `config_js` is not a Jitsi config.
pub fn from_config_js(meeting_url: &str, config_js: &str) -> Option<Deployment> {
    let url = Url::parse(meeting_url).ok()?;
    let room = url
        .path_segments()?
        .rfind(|s| !s.is_empty())?
        .to_lowercase();
    let domain = value(config_js, "domain")?;
    let login_domain = value(config_js, "anonymousdomain").unwrap_or_else(|| domain.clone());
    let muc = value(config_js, "muc").unwrap_or_else(|| format!("conference.{domain}"));
    let focus = value(config_js, "focus").unwrap_or_else(|| format!("focus.{domain}"));
    let host = url.host_str()?;
    let base = value(config_js, "websocket")
        .unwrap_or_else(|| format!("wss://{host}/xmpp-websocket"));
    let sep = if base.contains('?') { '&' } else { '?' };
    Some(Deployment {
        login_domain,
        muc,
        focus,
        websocket: format!("{base}{sep}room={room}"),
        room,
    })
}

/// The string value of `key` in `key: <expr>` or `.key = <expr>`.
fn value(js: &str, key: &str) -> Option<String> {
    let bytes = js.as_bytes();
    let mut from = 0;
    while let Some(pos) = js[from..].find(key) {
        let start = from + pos;
        let end = start + key.len();
        from = end;
        let before = start.checked_sub(1).map(|i| bytes[i]);
        let ident_before = before.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_');
        let ident_after = bytes
            .get(end)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
        if ident_before || ident_after || in_comment(js, start) {
            continue;
        }
        let rest = js[end..].trim_start();
        let rest = rest
            .strip_prefix(':')
            .or_else(|| rest.strip_prefix('=').filter(|r| !r.starts_with('=')));
        if let Some(expr) = rest
            && let Some(v) = concat(expr)
        {
            return Some(v);
        }
    }
    None
}

fn in_comment(js: &str, at: usize) -> bool {
    let line_start = js[..at].rfind('\n').map_or(0, |i| i + 1);
    js[line_start..at].contains("//")
}

/// Evaluate a `'a' + ident + "b"` chain up to `,`, `;`, `}` or end of line.
fn concat(expr: &str) -> Option<String> {
    let mut out = String::new();
    let mut literal = false;
    let mut chars = expr.trim_start().chars().peekable();
    loop {
        match chars.peek().copied() {
            Some(q @ ('\'' | '"' | '`')) => {
                chars.next();
                for c in chars.by_ref() {
                    if c == q {
                        break;
                    }
                    out.push(c);
                }
                literal = true;
            }
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                while chars
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
                {
                    chars.next();
                }
            }
            _ => return None,
        }
        while chars.peek().is_some_and(|c| *c == ' ' || *c == '\t') {
            chars.next();
        }
        match chars.peek() {
            Some('+') => {
                chars.next();
                while chars.peek().is_some_and(|c| c.is_whitespace()) {
                    chars.next();
                }
            }
            _ => return literal.then_some(out),
        }
    }
}
