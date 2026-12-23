//! Slack message markup read as plain text: angle-bracket forms become names and link words.

use xbabel_core::{
    MessageLink, MessagePart, SplitMessage, is_web_link, split_message_fenced_blocks,
};

/// How a labelled link reads.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkStyle {
    /// In the stream: «label (address)» for an address that cannot be opened.
    LabelAndAddress,
    /// In the latest line of the list, and in code, which reads as written: the label.
    LabelOnly,
}

/// The latest line of a **Conversation** in the list.
pub(super) fn readable_latest_line(raw: &str, name_of: impl Fn(&str) -> Option<String>) -> String {
    readable_text(raw, &name_of, LinkStyle::LabelOnly).0
}

/// One history message: fenced blocks lifted out first, then text and sources are read.
/// The links belong to the text that is left.
pub(super) fn readable_message(
    raw: &str,
    name_of: impl Fn(&str) -> Option<String>,
) -> (SplitMessage, Vec<MessageLink>) {
    let mut split = split_message_fenced_blocks(raw);
    let (text, links) = readable_text(&split.text, &name_of, LinkStyle::LabelAndAddress);
    split.text = text;
    for part in &mut split.code_blocks {
        if let MessagePart::CodeBlock { source, .. } = part {
            *source = readable_text(source, &name_of, LinkStyle::LabelOnly).0;
        }
    }
    (split, links)
}

/// Replace each `<…>` form Slack sent. `name_of` reads the name cache; it asks Slack nothing.
fn readable_text(
    raw: &str,
    name_of: &impl Fn(&str) -> Option<String>,
    style: LinkStyle,
) -> (String, Vec<MessageLink>) {
    let mut links = Vec::new();
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(open) = rest.find('<') {
        out.push_str(&unescape(&rest[..open]));
        let after = &rest[open + 1..];
        // A `<` before the next `>` means this one opens nothing.
        let token = after
            .find(['<', '>'])
            .filter(|&at| after[at..].starts_with('>'))
            .map(|at| &after[..at]);
        match token.and_then(|token| Some((token.len(), readable_token(token, name_of, style)?))) {
            Some((length, shown)) => {
                if let Some((words, target)) = shown.link {
                    links.push(MessageLink {
                        range: out.len()..out.len() + words,
                        target,
                    });
                }
                out.push_str(&shown.text);
                rest = &after[length + 1..];
            }
            None => {
                out.push('<');
                rest = after;
            }
        }
    }
    out.push_str(&unescape(rest));
    (out, links)
}

/// The three characters Slack escapes, read in one pass: `&amp;lt;` ends as `&lt;`.
/// Runs after the bracket forms, so a typed `<` never turns into markup.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let (shown, length) = [("&amp;", '&'), ("&lt;", '<'), ("&gt;", '>')]
            .into_iter()
            .find(|(escape, _)| rest.starts_with(escape))
            .map_or(('&', 1), |(escape, shown)| (shown, escape.len()));
        out.push(shown);
        rest = &rest[length..];
    }
    out.push_str(rest);
    out
}

/// What one bracketed form shows.
struct Shown {
    text: String,
    /// For a link: how many bytes of `text` are its words, and its target.
    link: Option<(usize, String)>,
}

impl From<String> for Shown {
    fn from(text: String) -> Self {
        Self { text, link: None }
    }
}

/// `None` keeps the text as Slack sent it.
fn readable_token(
    token: &str,
    name_of: &impl Fn(&str) -> Option<String>,
    style: LinkStyle,
) -> Option<Shown> {
    let (target, label) = match token.split_once('|') {
        Some((target, label)) => (
            target,
            Some(unescape(label)).filter(|label| !label.is_empty()),
        ),
        None => (token, None),
    };
    let label = label.as_deref();
    if matches!(target, "@" | "#") {
        return None;
    }
    if let Some(user_id) = target.strip_prefix('@') {
        let name = name_of(user_id)
            .or_else(|| label.map(str::to_string))
            .unwrap_or_else(|| user_id.to_string());
        return Some(format!("@{name}").into());
    }
    if let Some(channel_id) = target.strip_prefix('#') {
        return Some(format!("#{}", label.unwrap_or(channel_id)).into());
    }
    if let Some(group_id) = target.strip_prefix("!subteam^") {
        let handle = label.unwrap_or(group_id);
        return Some(format!("@{}", handle.trim_start_matches('@')).into());
    }
    if let Some(keyword @ ("here" | "channel" | "everyone")) = target.strip_prefix('!') {
        return Some(format!("@{keyword}").into());
    }
    // A date and any command unknown here: the fallback words Slack sends.
    if target.starts_with('!') {
        return label.map(|label| label.to_string().into());
    }
    let (scheme, rest) = split_scheme(target)?;
    // A mail address and a phone number read without their scheme.
    let address = match scheme {
        "mailto" | "tel" => rest,
        _ => target,
    };
    Some(link_words(
        label,
        &unescape(address),
        unescape(target),
        style,
    ))
}

/// «scheme:rest» of a link target. `None` for a target that is no URI.
fn split_scheme(target: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = target.split_once(':')?;
    let is_scheme = scheme.starts_with(|first: char| first.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    (is_scheme && !rest.is_empty() && !target.contains(char::is_whitespace))
        .then_some((scheme, rest))
}

/// A web link reads as its label: its target goes beside the text. Any other address cannot be
/// opened, so the stream keeps it in brackets.
fn link_words(label: Option<&str>, address: &str, target: String, style: LinkStyle) -> Shown {
    let words = label.unwrap_or(address);
    let text = if words == address || style == LinkStyle::LabelOnly || is_web_link(&target) {
        words.to_string()
    } else {
        format!("{words} ({address})")
    };
    Shown {
        link: Some((words.len(), target)),
        text,
    }
}
