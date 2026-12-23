//! Text the **Hub** writes to Slack: how it is escaped, and `chat.update` / `chat.delete`
//! for an own message.

use super::markup::unescape;
use super::{SlackHttpChatProvider, SlackOk};
use xbabel_core::{ProviderError, bare_web_links, split_message_fenced_blocks};

/// Slack reads `&`, `<`, and `>` as markup. Every outgoing text goes through this, so typed
/// words such as `<!channel>` stay words and notify nobody.
pub(super) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The text of an edit. `chat.update` with `parse=none` links no address on its own, so each
/// bare one is written as `<address>`. A `|` would end the address and start a label, so such
/// an address stays as typed.
fn edit_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut done = 0;
    for range in bare_web_links(text) {
        let address = &text[range.clone()];
        if address.contains('|') {
            continue;
        }
        out.push_str(&escape(&text[done..range.start]));
        out.push_str(&format!("<{}>", escape(address)));
        done = range.end;
    }
    out.push_str(&escape(&text[done..]));
    out
}

/// Whether an edit of the shown words would lose something of the message `raw`. Slack escapes
/// a typed `<`, so every `<…>` is markup, and only a bare web link comes back from its words.
pub(super) fn loses_as_plain_text(raw: &str) -> bool {
    // A fenced block is lifted out of the shown words, so saving them would delete it.
    !split_message_fenced_blocks(raw).code_blocks.is_empty()
        || raw.split('<').skip(1).any(|after| {
            after
                .split_once('>')
                .is_some_and(|(token, _)| !is_bare_link(token))
        })
}

/// A web address that `edit_text` writes back as the same link. A mail link is not one.
fn is_bare_link(token: &str) -> bool {
    let address = unescape(token);
    !address.contains('|')
        && bare_web_links(&address)
            .first()
            .is_some_and(|found| *found == (0..address.len()))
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
        let text = edit_text(text);
        let updated: SlackOk = self.post_form(
            "chat.update",
            &[
                ("channel", conversation_id),
                ("ts", message_id),
                ("text", &text),
                // `chat.update` defaults to `client`, which would turn a typed «@channel» or
                // «#name» into a mention. `none` also stops Slack linking addresses, so
                // `edit_text` marks them. `chat.postMessage` is sent without `parse` and
                // links them itself.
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
