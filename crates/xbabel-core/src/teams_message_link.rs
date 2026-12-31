//! Links to one Teams message, as «Copy link» in Teams writes them.

/// The **Conversation** or **Channel** and the message a link names, by their Teams ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamsMessageLink {
    pub conversation_id: String,
    pub message_id: String,
}

/// Reads `/l/message/<conversation>/<message>` on a Teams host. `None` for every other address.
pub fn teams_message_link(url: &str) -> Option<TeamsMessageLink> {
    let (scheme, rest) = url.trim().split_once("://")?;
    if !(scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http")) {
        return None;
    }
    // The whole authority must be the host: a user part before an `@` leads elsewhere.
    let (host, path) = rest.split_once('/')?;
    if !HOSTS.iter().any(|teams| host.eq_ignore_ascii_case(teams)) {
        return None;
    }
    let path = path.split(['?', '#']).next()?;
    let (conversation, message) = path.strip_prefix("l/message/")?.split_once('/')?;
    let message = message.strip_suffix('/').unwrap_or(message);
    if message.contains('/') {
        return None;
    }
    let id = |encoded: &str| percent_decoded(encoded).filter(|id| !id.is_empty());
    Some(TeamsMessageLink {
        conversation_id: id(conversation)?,
        message_id: id(message)?,
    })
}

const HOSTS: [&str; 2] = ["teams.microsoft.com", "teams.cloud.microsoft"];

/// `text` with every `%XX` read as its byte. `None` for a broken escape or bytes that are no text.
pub(crate) fn percent_decoded(text: &str) -> Option<String> {
    let mut parts = text.split('%');
    let mut bytes = parts.next()?.as_bytes().to_vec();
    for part in parts {
        let (digits, rest) = part.split_at_checked(2)?;
        if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        bytes.push(u8::from_str_radix(digits, 16).ok()?);
        bytes.extend_from_slice(rest.as_bytes());
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(url: &str) -> Option<(String, String)> {
        teams_message_link(url).map(|link| (link.conversation_id, link.message_id))
    }

    fn ids(conversation: &str, message: &str) -> Option<(String, String)> {
        Some((conversation.into(), message.into()))
    }

    #[test]
    fn a_message_link_names_its_conversation_and_message() {
        assert_eq!(
            read("https://teams.microsoft.com/l/message/19:Ab_c@unq.gbl.spaces/1700000000001"),
            ids("19:Ab_c@unq.gbl.spaces", "1700000000001")
        );
    }

    #[test]
    fn a_percent_encoded_link_with_a_query_names_the_same() {
        assert_eq!(
            read(
                "HTTPS://Teams.Cloud.Microsoft/l/message/19%3aAb%40thread.tacv2/1700000000001/?tenantId=t&parentMessageId=5#x"
            ),
            ids("19:Ab@thread.tacv2", "1700000000001")
        );
    }

    #[test]
    fn a_look_alike_host_names_nothing() {
        for host in [
            "teams.microsoft.com.example.org",
            "evilteams.microsoft.com",
            "teams.microsoft.com@example.org",
            "teams.microsoft.com:x@example.org",
            "example.org?teams.microsoft.com",
            "teams.live.com",
        ] {
            let url = format!("https://{host}/l/message/19:a@thread.v2/17");
            assert_eq!(read(&url), None, "{url}");
        }
    }

    #[test]
    fn another_path_names_nothing() {
        for path in [
            "l/meetup-join/19%3ameeting_a%40thread.v2/0",
            "l/message/19:a@thread.v2",
            "l/message/19:a@thread.v2/",
            "l/message//17",
            "l/message/19:a@thread.v2/17/18",
            "l/message/19%3/17",
            "l/message/19%ff/17",
            "l/channel/19:a@thread.tacv2/General",
            "x/l/message/19:a@thread.v2/17",
            "",
        ] {
            let url = format!("https://teams.microsoft.com/{path}");
            assert_eq!(read(&url), None, "{url}");
        }
        assert_eq!(read("msteams:/l/message/19:a@thread.v2/17"), None);
        assert_eq!(read("https://teams.microsoft.com"), None);
    }
}
