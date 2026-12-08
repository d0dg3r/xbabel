//! RFC 7395 stream open, SASL ANONYMOUS and resource bind over an XMPP WebSocket.

use tokio::sync::mpsc;

use crate::ports::FrameLink;
use crate::xml::Elem;

/// A logged-in XMPP stream: the bound JID and both frame directions.
pub(crate) struct Xmpp {
    pub jid: String,
    pub out: mpsc::UnboundedSender<String>,
    pub incoming: mpsc::UnboundedReceiver<String>,
}

impl Xmpp {
    pub fn send(&self, frame: String) {
        let _ = self.out.send(frame);
    }

    /// The next parsable frame; `None` when the WebSocket closed.
    pub async fn next(&mut self) -> Option<Elem> {
        loop {
            let frame = self.incoming.recv().await?;
            if let Ok(e) = Elem::parse(&frame) {
                return Some(e);
            }
        }
    }

    /// The bound JID's username: the server-assigned guest id.
    pub fn endpoint_id(&self) -> String {
        self.jid
            .split('@')
            .next()
            .unwrap_or("")
            .chars()
            .take(8)
            .collect()
    }
}

fn open_frame(domain: &str) -> String {
    format!(
        r#"<open xmlns="urn:ietf:params:xml:ns:xmpp-framing" to="{}" version="1.0"/>"#,
        crate::xml::esc(domain)
    )
}

async fn read_until(
    incoming: &mut mpsc::UnboundedReceiver<String>,
    name: &str,
) -> Result<Elem, String> {
    loop {
        let frame = incoming.recv().await.ok_or("XMPP-WebSocket geschlossen")?;
        let Ok(e) = Elem::parse(&frame) else {
            continue;
        };
        if matches!(e.name.as_str(), "close" | "failure" | "error") {
            return Err(format!("XMPP abgelehnt: {}", e.name));
        }
        if e.name == name {
            return Ok(e);
        }
    }
}

pub(crate) async fn login(link: FrameLink, domain: &str) -> Result<Xmpp, String> {
    let FrameLink {
        outgoing: out,
        mut incoming,
    } = link;
    let send = |s: String| {
        out.send(s)
            .map_err(|_| "XMPP-WebSocket geschlossen".to_string())
    };
    send(open_frame(domain))?;
    let features = read_until(&mut incoming, "features").await?;
    let anonymous = features
        .child("mechanisms")
        .is_some_and(|m| m.all("mechanism").any(|x| x.text.trim() == "ANONYMOUS"));
    if !anonymous {
        return Err(format!("kein Gastzugang (SASL ANONYMOUS) auf {domain}"));
    }
    send(r#"<auth xmlns="urn:ietf:params:xml:ns:xmpp-sasl" mechanism="ANONYMOUS"/>"#.into())?;
    read_until(&mut incoming, "success").await?;
    send(open_frame(domain))?;
    read_until(&mut incoming, "features").await?;
    send(
        r#"<iq xmlns="jabber:client" type="set" id="bind-1"><bind xmlns="urn:ietf:params:xml:ns:xmpp-bind"/></iq>"#
            .into(),
    )?;
    let bound = read_until(&mut incoming, "iq").await?;
    let jid = bound
        .child("bind")
        .and_then(|b| b.child("jid"))
        .map(|j| j.text.trim().to_string())
        .ok_or("keine gebundene JID")?;
    Ok(Xmpp { jid, out, incoming })
}
