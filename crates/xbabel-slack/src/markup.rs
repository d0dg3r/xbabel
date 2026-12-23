//! Slack message markup read as plain text: angle-bracket forms become names and link words.

use xbabel_core::{MessagePart, SplitMessage, split_message_fenced_blocks};

/// How a labelled link reads.
#[derive(Clone, Copy)]
enum LinkStyle {
    /// In the stream: «label (address)», so that no address is lost.
    LabelAndAddress,
    /// In the latest line of the list: the label.
    LabelOnly,
}

/// The latest line of a **Conversation** in the list.
pub(super) fn readable_latest_line(raw: &str, name_of: impl Fn(&str) -> Option<String>) -> String {
    readable_text(raw, &name_of, LinkStyle::LabelOnly)
}

/// One history message: fenced blocks lifted out first, then text and sources read alike.
pub(super) fn readable_message(
    raw: &str,
    name_of: impl Fn(&str) -> Option<String>,
) -> SplitMessage {
    let mut split = split_message_fenced_blocks(raw);
    let read = |text: &str| readable_text(text, &name_of, LinkStyle::LabelAndAddress);
    split.text = read(&split.text);
    for part in &mut split.code_blocks {
        if let MessagePart::CodeBlock { source, .. } = part {
            *source = read(source);
        }
    }
    split
}

/// Replace each `<…>` form Slack sent. `name_of` reads the name cache; it asks Slack nothing.
fn readable_text(raw: &str, name_of: &impl Fn(&str) -> Option<String>, links: LinkStyle) -> String {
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
        match token.and_then(|token| Some((token.len(), readable_token(token, name_of, links)?))) {
            Some((length, shown)) => {
                out.push_str(&shown);
                rest = &after[length + 1..];
            }
            None => {
                out.push('<');
                rest = after;
            }
        }
    }
    out.push_str(&unescape(rest));
    out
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

/// What one bracketed form shows. `None` keeps the text as Slack sent it.
fn readable_token(
    token: &str,
    name_of: &impl Fn(&str) -> Option<String>,
    links: LinkStyle,
) -> Option<String> {
    let (target, label) = match token.split_once('|') {
        Some((target, label)) => (target, Some(unescape(label))),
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
        return Some(format!("@{name}"));
    }
    if let Some(channel_id) = target.strip_prefix('#') {
        return Some(format!("#{}", label.unwrap_or(channel_id)));
    }
    if let Some(group_id) = target.strip_prefix("!subteam^") {
        let handle = label.unwrap_or(group_id);
        return Some(format!("@{}", handle.trim_start_matches('@')));
    }
    if let Some(keyword @ ("here" | "channel" | "everyone")) = target.strip_prefix('!') {
        return Some(format!("@{keyword}"));
    }
    if target.starts_with("!date^") {
        return label.map(str::to_string);
    }
    if let Some(mail) = target.strip_prefix("mailto:") {
        return Some(link_words(label, &unescape(mail), links));
    }
    if ["http://", "https://"]
        .iter()
        .any(|scheme| target.starts_with(scheme))
    {
        return Some(link_words(label, &unescape(target), links));
    }
    None
}

fn link_words(label: Option<&str>, address: &str, links: LinkStyle) -> String {
    match (label.filter(|label| !label.is_empty()), links) {
        (Some(label), LinkStyle::LabelOnly) => label.to_string(),
        (Some(label), LinkStyle::LabelAndAddress) if label != address => {
            format!("{label} ({address})")
        }
        _ => address.to_string(),
    }
}
