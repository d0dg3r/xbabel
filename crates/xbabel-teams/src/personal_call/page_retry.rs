//! The retry screen a placed Personal **Call** ends on when it never connected (call-tones
//! ticket 04, live 2026-12-10 17:47): the page shows the alert text («Declined») and a Dismiss
//! button, and stays there. The **Provider** presses Dismiss once. DOM only, no tokens or storage.

use xbabel_core::ProviderError;

/// Presses the retry screen's Dismiss button. One look, at most one click, no waits.
const PERSONAL_DISMISS_RETRY_JS: &str = r#"
const button = document.querySelector('[data-tid="calling-retry-cancelbutton"]');
if (!button) {
  return { dismissed: false };
}
button.click();
return { dismissed: true };
"#;

/// Dismisses the page's retry screen. A page that no longer shows it reports so.
pub(super) async fn dismiss_retry_screen(session: &session::Session) -> Result<(), ProviderError> {
    let value = session
        .run_page_script(
            session::App::Personal,
            PERSONAL_DISMISS_RETRY_JS,
            &serde_json::json!({}),
            true,
        )
        .await
        .map_err(|error| ProviderError::new(error.to_string()))?;
    if value.get("dismissed").and_then(serde_json::Value::as_bool) == Some(true) {
        Ok(())
    } else {
        Err(ProviderError::new(
            "Personal page shows no retry screen to dismiss",
        ))
    }
}
