//! The meeting's chat, the **MeetingChat** of the **Call**: MUC `groupchat` bodies in and out.

use xbabel_core::ChatLine;

use crate::ns;
use crate::roster::Roster;
use crate::xml::{B, Elem};

/// A `groupchat` body from another **Participant**, with the sender's nick. Our own message
/// coming back from the room, a subject change or a message without a body is no line.
pub fn incoming_line(e: &Elem, room_jid: &str, roster: &Roster, seq: u64) -> Option<ChatLine> {
    if e.name != "message" || e.a("type") != "groupchat" {
        return None;
    }
    let body = e.child("body")?.text.trim().to_string();
    let resource = e.a("from").strip_prefix(room_jid)?.strip_prefix('/')?;
    if body.is_empty() || resource.is_empty() || resource == roster.own_endpoint() {
        return None;
    }
    let nick = e
        .child("nick")
        .map(|n| n.text.trim().to_string())
        .filter(|n| !n.is_empty())
        .or_else(|| roster.nick_of(resource))
        .unwrap_or_else(|| resource.to_string());
    let mut line = ChatLine::plain(format!("jitsi-chat-{seq}"), body);
    line.sender_id = Some(resource.to_string());
    line.sender_name = Some(nick);
    Some(line)
}

/// Our message into the room, under our nick.
pub fn outgoing_message(room_jid: &str, body: &str, nick: &str) -> String {
    B::new("message")
        .a("xmlns", ns::CLIENT)
        .a("to", room_jid)
        .a("type", "groupchat")
        .c(B::new("body").t(body))
        .c(B::new("nick").a("xmlns", ns::NICK).t(nick))
        .s()
}
