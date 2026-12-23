//! Reactions on Slack messages: what `conversations.history` sent, as message parts, and
//! `reactions.add` for the three the **Hub** offers.

use super::{SlackHttpChatProvider, SlackOk};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;
use xbabel_core::{MessagePart, ProviderError};

/// One `reactions` entry of a Slack message.
#[derive(Debug, Deserialize)]
pub(super) struct WireReaction {
    name: String,
    /// Slack can cut this list short; `count` is the whole number.
    #[serde(default)]
    users: Vec<String>,
    #[serde(default)]
    count: usize,
}

/// One part per counted reaction, keyed by what the stream shows.
pub(super) fn reaction_parts(reactions: Vec<WireReaction>) -> impl Iterator<Item = MessagePart> {
    reactions.into_iter().flat_map(|reaction| {
        let key = shown_key(&reaction.name);
        let mut users = reaction.users.into_iter();
        (0..reaction.count).map(move |_| MessagePart::Reaction {
            key: key.clone(),
            user_id: users.next(),
        })
    })
}

/// Glyph per Slack emoji name, from the data set Slack follows (see the file's header).
static GLYPHS: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
    include_str!("emoji_names.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .collect()
});

/// A skin tone (`+1::skin-tone-3`) reads as its base emoji.
fn shown_key(name: &str) -> String {
    let name = name.split("::").next().unwrap_or(name);
    GLYPHS
        .get(name)
        .map(|glyph| glyph.to_string())
        .unwrap_or_else(|| format!(":{name}:"))
}

/// The Slack emoji name of a reaction the **Hub** offers.
fn slack_name(offered: &str) -> Option<&'static str> {
    match offered {
        "like" => Some("+1"),
        "heart" => Some("heart"),
        "laugh" => Some("joy"),
        _ => None,
    }
}

impl SlackHttpChatProvider {
    pub(super) fn post_reaction(
        &self,
        conversation_id: &str,
        message_id: &str,
        offered: &str,
    ) -> Result<(), ProviderError> {
        let name = slack_name(offered).ok_or_else(|| ProviderError::unsupported("add_reaction"))?;
        let added: SlackOk = self.post_form(
            "reactions.add",
            &[
                ("channel", conversation_id),
                ("timestamp", message_id),
                ("name", name),
            ],
        )?;
        if !added.ok && added.error.as_deref() != Some("already_reacted") {
            return Err(ProviderError::new(
                added.error.unwrap_or_else(|| "reactions.add failed".into()),
            ));
        }
        Ok(())
    }
}
