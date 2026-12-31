//! Which rows hold an unread mention of the user, or an unread reply to them, by the Teams
//! activity feed (today-mentions 01, 02). `chatsvc::mentions_of` knows two mention types only and
//! no replies, so the mapping lives here.

use std::collections::BTreeSet;

use chatsvc::messages::MessageTransport;
use chatsvc::{ActivityFeed, ActivityItem};

const MENTIONS: [&str; 3] = ["mention", "mentionInCommunity", "mentionInChat"];
const REPLIES: [&str; 2] = ["reply", "replyToReply"];

/// The rows of one feed read. A feed that cannot be read names none: a fault there costs only
/// these rows, never the list.
pub(crate) async fn mentioned_rows<T: MessageTransport>(feed: ActivityFeed<T>) -> Vec<String> {
    let Ok(snapshot) = feed.snapshot().await else {
        return Vec::new();
    };
    let rows: BTreeSet<String> = snapshot
        .items
        .iter()
        .filter(|item| !snapshot.is_read(item) && is_for_the_user(item))
        .filter_map(|item| row_of(&item.source_thread_id))
        .collect();
    rows.into_iter().collect()
}

/// A mention of a whole **Channel**, team or everybody does not count.
fn is_for_the_user(item: &ActivityItem) -> bool {
    let kind = item.activity_type.as_str();
    let subtype = item.activity_subtype.to_ascii_lowercase();
    REPLIES.contains(&kind)
        || (MENTIONS.contains(&kind) && matches!(subtype.as_str(), "person" | "tag"))
}

/// The listed id: a **Channel** activity may name the post behind it (`;messageid=…`).
fn row_of(thread_id: &str) -> Option<String> {
    let id = thread_id.split(';').next()?;
    (!id.is_empty()).then(|| id.to_owned())
}
