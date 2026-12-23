//! Text the **Hub** writes to Slack: how it is escaped, and `chat.update` / `chat.delete`
//! for an own message.

use super::{SlackHttpChatProvider, SlackOk};
use xbabel_core::{ProviderError, split_message_fenced_blocks};

/// Slack reads `&`, `<`, and `>` as markup. Every outgoing text goes through this, so typed
/// words such as `<!channel>` stay words and notify nobody.
pub(super) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Whether an edit of the shown words would lose something of the message `raw`. Slack escapes
/// a typed `<`, so every `<…>` is markup, and only a bare link comes back from its own words.
pub(super) fn loses_as_plain_text(raw: &str) -> bool {
    // A fenced block is lifted out of the shown words, so saving them would delete it.
    !split_message_fenced_blocks(raw).code_blocks.is_empty()
        || raw.split('<').skip(1).any(|after| {
            after
                .split_once('>')
                .is_some_and(|(token, _)| !is_bare_link(token))
        })
}

/// A link Slack makes again from the address alone.
fn is_bare_link(token: &str) -> bool {
    !token.contains('|')
        && ["http://", "https://", "mailto:"]
            .iter()
            .any(|scheme| token.starts_with(scheme))
}

/// One entry of a message's `blocks`, read for its kind alone.
#[derive(Debug, serde::Deserialize)]
pub(super) struct WireBlock {
    #[serde(default, rename = "type")]
    kind: String,
}

/// `chat.update` with `text` alone drops the blocks. `rich_text` is what typing makes and
/// the text repeats it; any other block would be gone.
pub(super) fn loses_blocks(blocks: &[WireBlock]) -> bool {
    blocks.iter().any(|block| block.kind != "rich_text")
}

impl SlackHttpChatProvider {
    pub(super) fn post_update(
        &self,
        conversation_id: &str,
        message_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        let text = escape(text);
        let updated: SlackOk = self.post_form(
            "chat.update",
            &[
                ("channel", conversation_id),
                ("ts", message_id),
                ("text", &text),
                // `chat.update` defaults to `client`, which would turn a typed «@channel» or
                // «#name» into a mention. `none` is what `chat.postMessage` does.
                ("parse", "none"),
            ],
        )?;
        if !updated.ok {
            return Err(ProviderError::new(
                updated.error.unwrap_or_else(|| "chat.update failed".into()),
            ));
        }
        Ok(())
    }

    /// `chat.delete` for good: Slack has no way to bring the message back.
    pub(super) fn post_delete(
        &self,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        let deleted: SlackOk = self.post_form(
            "chat.delete",
            &[("channel", conversation_id), ("ts", message_id)],
        )?;
        if !deleted.ok {
            return Err(ProviderError::new(
                deleted.error.unwrap_or_else(|| "chat.delete failed".into()),
            ));
        }
        Ok(())
    }
}
