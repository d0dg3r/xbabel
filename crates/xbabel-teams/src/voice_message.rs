//! A voice message as Teams writes it: the recording lies in the media store of Teams, the
//! message holds a card with its address and length. Org and Personal share this form.

use chatsvc::messages::{ConversationRef, MessageTransport, Messages};
use serde_json::{Value, json};
use xbabel_core::{MessagePart, ProviderError};

const CARD_TYPE: &str = "application/vnd.microsoft.card.audio";

/// What Teams calls the file of a voice message.
pub(crate) const FILE_NAME: &str = "voice_message.m4a";

/// Whether an entry of the `cards` property is a recording.
pub(crate) fn is_voice_card(card: &Value) -> bool {
    card["contentType"]
        .as_str()
        .is_some_and(|kind| kind.eq_ignore_ascii_case(CARD_TYPE))
}

/// The recording a card names. Only the media store of Teams gets the sign-in of the
/// **Account**, so a card with any other address is no recording.
pub(crate) fn voice_part(card: &Value) -> Option<MessagePart> {
    if !is_voice_card(card) {
        return None;
    }
    let parsed;
    let content = match &card["content"] {
        Value::String(text) => {
            parsed = serde_json::from_str::<Value>(text).ok()?;
            &parsed
        }
        content => content,
    };
    let url = content.pointer("/media/0/url")?.as_str()?;
    chatsvc::is_ams_object_url(url).then(|| MessagePart::Voice {
        url: url.to_owned(),
        seconds: content["duration"]
            .as_str()
            .and_then(iso_seconds)
            .unwrap_or_default(),
    })
}

/// `PT1M12.5S`, rounded down.
fn iso_seconds(text: &str) -> Option<u32> {
    let mut rest = text.strip_prefix("PT").filter(|rest| !rest.is_empty())?;
    let mut total = 0_f64;
    while !rest.is_empty() {
        let end = rest.find(['H', 'M', 'S'])?;
        let value: f64 = rest[..end].parse().ok()?;
        total += value
            * match &rest[end..=end] {
                "H" => 3600.,
                "M" => 60.,
                _ => 1.,
            };
        rest = &rest[end + 1..];
    }
    (0. ..f64::from(u32::MAX))
        .contains(&total)
        .then_some(total as u32)
}

/// Posts the message for a recording that already lies at `url`; answers the server message id.
pub(crate) async fn post_voice_message<T: MessageTransport>(
    messages: Messages<T>,
    conversation_id: &str,
    url: &str,
    seconds: u32,
    display_name: &str,
) -> Result<String, ProviderError> {
    // The id of the object in the media store is new for every upload.
    let card_id = url
        .split("/objects/")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .filter(|id| {
            !id.is_empty()
                && id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
        .ok_or_else(|| ProviderError::new("Sprachnachricht ohne Medienadresse"))?;
    let html = format!(
        r#"<p><span itemid="{card_id}" itemscope="" itemtype="http://schema.skype.com/InputExtension"></span></p>"#
    );
    // Teams writes the list of cards as JSON in a string.
    let cards = json!([{
        "cardClientId": card_id,
        "contentType": CARD_TYPE,
        "content": { "duration": format!("PT{seconds}S"), "media": [{ "url": url }] },
    }])
    .to_string();
    messages
        .post_message(
            &ConversationRef::chat(conversation_id),
            &html,
            display_name,
            &json!({ "cards": cards }),
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}
