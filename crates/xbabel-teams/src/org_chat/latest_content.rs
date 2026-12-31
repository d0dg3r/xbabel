//! The last message of a list row, Org or Personal: its words as one line, or what it is when
//! it has none.

use super::*;
use xbabel_core::LatestContent;

/// The latest line of a list row, from the `lastMessage` of the row. A system message has none.
pub(crate) fn latest_line_of(last_message: &Value) -> String {
    // The Personal list writes some names in camel case.
    let message_type = last_message["messagetype"]
        .as_str()
        .or_else(|| last_message["messageType"].as_str())
        .unwrap_or("");
    if message_type.starts_with("ThreadActivity/") || message_type.starts_with("Control/") {
        return String::new();
    }
    if property_timestamp_set(last_message, "deletetime") {
        return LatestContent::Deleted.latest_line().to_owned();
    }
    // The list does not know who reads it, so the sender does not see the words here either.
    if super::policy_mark::policy_mark(last_message, false).is_some_and(|mark| mark.blocked) {
        return String::new();
    }
    let content = last_message["content"].as_str().unwrap_or("");
    let words = readable_latest_line(content, message_type);
    if !words.is_empty() {
        return words;
    }
    let mut parts = image_parts(content);
    parts.extend(gif_parts(content));
    parts.extend(file_parts(last_message));
    parts.extend(card_parts(last_message));
    LatestContent::of_parts(&parts)
        .map(|kind| kind.latest_line().to_owned())
        .unwrap_or_default()
}
