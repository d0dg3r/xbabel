//! `msteams:` links, as other applications hand them to the **Hub**.

use crate::{MeetingPlatform, TeamsMessageLink, detect_meeting_platform, teams_message_link};

/// Longer than any link Teams writes; a longer text is not read.
pub const MAX_TEAMS_LINK_BYTES: usize = 8 * 1024;

/// Where an `msteams:` link leads.
#[derive(Clone, PartialEq, Eq)]
pub enum TeamsLink {
    Message(TeamsMessageLink),
    /// A **Conversation** or **Channel**, by its Teams id.
    Conversation(String),
    /// The `https` address of a meeting.
    Meeting(String),
}

/// Names the kind only: ids and meeting addresses do not belong in a log.
impl std::fmt::Debug for TeamsLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Message(_) => "Message(..)",
            Self::Conversation(_) => "Conversation(..)",
            Self::Meeting(_) => "Meeting(..)",
        })
    }
}

/// Whether `text` uses the scheme at all, readable or not.
pub fn is_msteams_link(text: &str) -> bool {
    text.trim()
        .split_once(':')
        .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("msteams"))
}

/// Reads an `msteams:` link. `None` for any other scheme, another host, and every path but a
/// message, a **Conversation**, a **Channel** and a meeting: nothing that calls or writes.
pub fn teams_link(text: &str) -> Option<TeamsLink> {
    let text = text.trim();
    if text.len() > MAX_TEAMS_LINK_BYTES
        || text.chars().any(|c| c.is_control() || c.is_whitespace())
        || !is_msteams_link(text)
    {
        return None;
    }
    let rest = text.split_once(':')?.1;
    let (host, path) = match rest.strip_prefix("//") {
        Some(rest) => rest.split_once('/')?,
        None => ("", rest.strip_prefix('/')?),
    };
    let host = match host.to_ascii_lowercase().as_str() {
        "" | "teams.microsoft.com" => "teams.microsoft.com",
        "teams.cloud.microsoft" => "teams.cloud.microsoft",
        "teams.live.com" => "teams.live.com",
        _ => return None,
    };
    let url = format!("https://{host}/{path}");
    if let Some(link) = teams_message_link(&url) {
        return Some(TeamsLink::Message(link));
    }
    if detect_meeting_platform(&url) == Some(MeetingPlatform::Teams) {
        return Some(TeamsLink::Meeting(url));
    }
    let mut parts = path.split(['?', '#']).next()?.split('/');
    let kind = (parts.next()?, parts.next()?);
    if !matches!(kind, ("l", "chat" | "channel")) {
        return None;
    }
    let id = crate::teams_message_link::percent_decoded(parts.next()?)?;
    // `0` stands for a new **Conversation** with the people in the query.
    id.starts_with("19:").then_some(TeamsLink::Conversation(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message() -> Option<TeamsLink> {
        Some(TeamsLink::Message(TeamsMessageLink {
            conversation_id: "19:Ab@thread.v2".into(),
            message_id: "1700000000001".into(),
        }))
    }

    #[test]
    fn every_spelling_of_a_message_link_names_the_same_message() {
        let path = "l/message/19%3AAb%40thread.v2/1700000000001?context=x";
        for start in [
            "msteams:/",
            "msteams:///",
            "MSTeams://teams.microsoft.com/",
            "msteams://teams.cloud.microsoft/",
        ] {
            assert_eq!(teams_link(&format!("{start}{path}")), message(), "{start}");
        }
    }

    #[test]
    fn a_conversation_and_a_channel_link_name_their_row() {
        for path in [
            "l/chat/19%3aAb%40thread.v2/conversations?context=x",
            "l/chat/19:Ab@thread.v2",
            "l/channel/19%3AAb%40thread.v2/General?groupId=g",
        ] {
            assert_eq!(
                teams_link(&format!("msteams:/{path}")),
                Some(TeamsLink::Conversation("19:Ab@thread.v2".into())),
                "{path}"
            );
        }
    }

    #[test]
    fn a_meeting_link_keeps_its_web_address() {
        for (link, url) in [
            (
                "msteams:/l/meetup-join/19%3ameeting_a%40thread.v2/0?context=x",
                "https://teams.microsoft.com/l/meetup-join/19%3ameeting_a%40thread.v2/0?context=x",
            ),
            (
                "msteams://teams.live.com/meet/123?p=abc",
                "https://teams.live.com/meet/123?p=abc",
            ),
        ] {
            assert_eq!(teams_link(link), Some(TeamsLink::Meeting(url.into())));
        }
    }

    #[test]
    fn anything_else_is_refused() {
        let long = format!("msteams:/l/chat/19:{}", "a".repeat(MAX_TEAMS_LINK_BYTES));
        for text in [
            "",
            "msteams:",
            "msteams:/",
            "msteams:l/message/19:a/1",
            "https://teams.microsoft.com/l/message/19:a/1",
            "msteams://example.org/l/message/19:a/1",
            "msteams://teams.microsoft.com@example.org/l/message/19:a/1",
            "msteams:/l/call/0/0?users=ada@example.org",
            "msteams:/l/chat/0/0?users=ada@example.org&message=hi",
            "msteams:/l/app/1",
            "msteams:/l/chat/19:a\nmsteams:/l/chat/19:b",
            "msteams:/l/chat/%zz",
            &long,
        ] {
            assert_eq!(teams_link(text), None, "{text:.60}");
        }
    }

    #[test]
    fn the_debug_text_holds_nothing_of_the_link() {
        let shown = format!("{:?}", teams_link("msteams:/l/chat/19:secret@thread.v2"));
        assert_eq!(shown, "Some(Conversation(..))");
    }
}
