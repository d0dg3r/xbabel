//! Pictures of a Personal **Conversation**: which address gets the token of the page.
//!
//! A Teams media object answers only with that token, so it takes the engine's download inside the
//! page. Every other address keeps the plain page fetch and never sees the token (ADR-0004).

use chatsvc::personal::{download_file_up_to, personal_file_url};
use session::{App, Session};
use xbabel_core::ProviderError;

/// The limit of `fetch_session_media_bytes`, so both paths refuse the same pictures.
const PICTURE_MAX_BYTES: usize = 8 * 1024 * 1024;

pub(super) async fn fetch_media(session: &Session, url: &str) -> Result<Vec<u8>, ProviderError> {
    if personal_file_url(url).is_none() {
        return crate::org_chat::fetch_session_media_bytes(session, App::Personal, url).await;
    }
    match download_file_up_to(session, url, PICTURE_MAX_BYTES).await {
        Ok(bytes) if !bytes.is_empty() => Ok(bytes),
        Ok(_) => Err(ProviderError::new("Medienabruf fehlgeschlagen")),
        Err(err) => Err(refusal(&err)),
    }
}

/// The page asked with its token, so its answer text is not repeated: only the status is.
fn refusal(err: &chatsvc::Error) -> ProviderError {
    ProviderError::new(match err {
        chatsvc::Error::Session(session::Error::Api { status, .. }) => {
            format!("Medienabruf fehlgeschlagen (HTTP {status})")
        }
        chatsvc::Error::AccessDenied => "Medienabruf fehlgeschlagen (HTTP 403)".to_owned(),
        _ => "Medienabruf fehlgeschlagen".to_owned(),
    })
}
