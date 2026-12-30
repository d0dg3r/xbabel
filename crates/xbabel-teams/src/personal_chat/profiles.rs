//! Teams Personal short profiles on `teams.live.com`: Direct titles and emails, and the
//! **Avatar** of a consumer **Participant** (ADR-0032).
//!
//! The photo comes from the Personal MT `profilepicturev2` proxy with the `imageUri` that
//! `fetchShortProfile` returns. The proxy runs as a binary page-fetch, so cookies and tokens stay
//! in the page.

use std::collections::HashMap;
use std::sync::Arc;

use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{Method, Request};
use xbabel_core::{ConversationKind, ConversationSummary, ProviderError, ProviderPhotoFetcher};

use super::PersonalLivePageFetchTransport;
use crate::org_chat::decode_base64;

const SHORT_PROFILE_URL: &str = "https://teams.live.com/api/mt/beta/users/fetchShortProfile?isMailAddress=false&enableGuest=true&skypeTeamsInfo=true&canBeSmtpAddress=false&includeIBBarredUsers=false&includeDisabledAccounts=false&ggEnabled=true";

/// `size` of the photo proxy. The live check (2026-12-07) got real 240x240 JPEGs here, the
/// same size the Org path stores.
const PERSONAL_AVATAR_PHOTO_SIZE: &str = "HR240x240";

/// Background fetcher for the **Avatar** of a consumer **Participant** (`8:live:`), or `None`
/// for any other MRI kind. Work identities are served by the Org **Account**.
pub(super) fn photo_fetcher(
    runtime: tokio::runtime::Handle,
    transport: Arc<dyn PersonalLivePageFetchTransport>,
    mri: &str,
) -> Option<ProviderPhotoFetcher> {
    if !mri.starts_with("8:live:") {
        return None;
    }
    let mri = mri.to_owned();
    Some(Box::new(move || {
        transport
            .fetch_participant_photo(&runtime, &mri)
            .map_err(|err| err.message)
    }))
}

/// Photo bytes and content type of one consumer **Participant**. `Ok(None)` when its profile
/// has an empty `imageUri` (no proxy call, so no server-drawn initials image) or the proxy
/// answers `404`. Any other failure, a missing profile included, is an error, so the **Hub**
/// backs off instead of marking «no photo».
pub(super) async fn fetch_photo<T: MessageTransport>(
    transport: &T,
    mri: &str,
) -> Result<Option<(Vec<u8>, String)>, ProviderError> {
    let answer = transport
        .send(Request::with_body(
            Method::Post,
            SHORT_PROFILE_URL,
            json!([mri]),
        ))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "Personal-Kurzprofil HTTP {}",
            answer.status
        )));
    }
    let Some((display_name, image_uri)) = short_profile_image(&answer.body, mri)? else {
        return Ok(None);
    };
    let url = format!(
        "https://teams.live.com/api/mt/beta/users/{mri}/profilepicturev2?displayname={}&imageUri={}&size={PERSONAL_AVATAR_PHOTO_SIZE}",
        encode_uri_component(&display_name),
        encode_uri_component(&image_uri),
    );
    let answer = transport
        .send(Request::binary_get(url))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if answer.status == 404 {
        return Ok(None);
    }
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "Personal-Profilbild HTTP {}",
            answer.status
        )));
    }
    let encoded = answer
        .body
        .get("base64")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ProviderError::new("Personal-Profilbild ohne Inhalt"))?;
    let bytes = decode_base64(encoded)
        .ok_or_else(|| ProviderError::new("Personal-Profilbild ungültiges Base64"))?;
    let content_type = answer
        .body
        .get("contentType")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("image/jpeg")
        .to_owned();
    Ok(Some((bytes, content_type)))
}

/// `(displayName, imageUri)` of `mri` in a `fetchShortProfile` answer. `Ok(None)` only when the
/// profile is there with an empty `imageUri`; a missing profile is an error (back off, no marker).
/// The name in the short profile of `mri`, or `None` when it cannot be read.
pub(crate) async fn short_profile_name<T: MessageTransport>(
    transport: &T,
    mri: &str,
) -> Option<String> {
    let request = Request::with_body(Method::Post, SHORT_PROFILE_URL, json!([mri]));
    let answer = transport.send(request).await.ok()?;
    if !answer.is_success() {
        return None;
    }
    let name = short_profile(&answer.body, mri).ok()?["displayName"]
        .as_str()?
        .trim();
    (!name.is_empty()).then(|| name.to_owned())
}

fn short_profile<'a>(body: &'a Value, mri: &str) -> Result<&'a Value, ProviderError> {
    body.get("value")
        .and_then(Value::as_array)
        .or_else(|| body.as_array())
        .into_iter()
        .flatten()
        .find(|item| {
            item.get("mri")
                .and_then(Value::as_str)
                .is_some_and(|item_mri| item_mri.eq_ignore_ascii_case(mri))
        })
        .ok_or_else(|| ProviderError::new("Personal-Kurzprofil ohne diesen Teilnehmer"))
}

fn short_profile_image(body: &Value, mri: &str) -> Result<Option<(String, String)>, ProviderError> {
    let profile = short_profile(body, mri)?;
    let Some(image_uri) = profile
        .get("imageUri")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|uri| !uri.is_empty())
    else {
        return Ok(None);
    };
    let display_name = profile
        .get("displayName")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    Ok(Some((display_name.to_owned(), image_uri.to_owned())))
}

/// JavaScript `encodeURIComponent`: the encoding Teams itself puts into the proxy URL.
fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Fill empty Direct titles and emails from `fetchShortProfile`. Lookup failures leave rows as they are.
pub(super) async fn enrich_missing_titles<T: MessageTransport>(
    transport: &T,
    summaries: &mut [ConversationSummary],
) {
    let mut lookup_keys: Vec<String> = Vec::new();
    for summary in summaries.iter() {
        if summary.kind != ConversationKind::Direct {
            continue;
        }
        let needs_name = summary.title.trim().is_empty();
        let needs_email = summary
            .direct_participant_email
            .as_deref()
            .is_none_or(|email| email.trim().is_empty());
        if !needs_name && !needs_email {
            continue;
        }
        let Some(pid) = summary.direct_participant_id.as_deref() else {
            continue;
        };
        let key = personal_short_profile_key(pid);
        if !key.is_empty() && !lookup_keys.contains(&key) {
            lookup_keys.push(key);
        }
    }
    if lookup_keys.is_empty() {
        return;
    }
    let mut names: HashMap<String, String> = HashMap::new();
    let mut emails: HashMap<String, String> = HashMap::new();
    for chunk in lookup_keys.chunks(100) {
        let Ok(answer) = transport
            .send(Request::with_body(
                Method::Post,
                SHORT_PROFILE_URL,
                json!(chunk),
            ))
            .await
        else {
            continue;
        };
        if !answer.is_success() {
            continue;
        }
        for profile in chatsvc::user_profiles::parse_user_profiles(&answer.body) {
            let key = personal_short_profile_key(&profile.user_id);
            if key.is_empty() {
                continue;
            }
            if let Some(name) = profile
                .display_name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
            {
                names.insert(key.clone(), name.to_owned());
            }
            if let Some(email) = profile.email.as_deref().filter(|email| email.contains('@')) {
                emails.insert(key, email.to_owned());
            }
        }
    }
    for summary in summaries.iter_mut() {
        if summary.kind != ConversationKind::Direct {
            continue;
        }
        let Some(pid) = summary.direct_participant_id.as_deref() else {
            continue;
        };
        let key = personal_short_profile_key(pid);
        if summary.title.trim().is_empty()
            && let Some(name) = names.get(&key)
        {
            summary.title = name.clone();
        }
        if summary.direct_participant_email.is_none()
            && let Some(email) = emails.get(&key)
        {
            summary.direct_participant_email = Some(email.clone());
        }
    }
}

fn personal_short_profile_key(id_or_mri: &str) -> String {
    let trimmed = id_or_mri.trim();
    if trimmed.is_empty() {
        String::new()
    } else if trimmed.starts_with("8:") {
        trimmed.to_owned()
    } else if trimmed.starts_with("live:") || trimmed.starts_with("orgid:") {
        format!("8:{trimmed}")
    } else {
        format!("8:orgid:{trimmed}")
    }
}
