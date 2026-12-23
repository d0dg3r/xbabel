//! Mute of a Personal **Call** on the windowless page (teams-personal-1to1-ring ticket 06):
//! the page owns the **Call**, so mute presses the page's own mic button. No tokens or storage.

use xbabel_core::ProviderError;

/// Mic button labels of the page. Live 2026-12-10 during a **Call**: «Mute mic». The muted
/// label is the Teams web one and waits for the manual check of ticket 06.
const MUTE_MIC: &str = "Mute mic";
const UNMUTE_MIC: &str = "Unmute mic";

/// Presses `args.press` unless the page already shows `args.shown` (the wanted state is on).
/// One look, at most one click, no waits.
const PERSONAL_PRESS_MIC_JS: &str = r#"
const find = function (label) {
  return document.querySelector('button[aria-label="' + String(label || "") + '"]');
};
if (find(args.shown)) {
  return { pressed: false, already: true };
}
const button = find(args.press);
if (!button) {
  return { pressed: false };
}
button.click();
return { pressed: true };
"#;

/// Mutes or unmutes the page's microphone by its own button.
pub(super) async fn press_page_mic(
    session: &session::Session,
    muted: bool,
) -> Result<(), ProviderError> {
    let (press, shown) = if muted {
        (MUTE_MIC, UNMUTE_MIC)
    } else {
        (UNMUTE_MIC, MUTE_MIC)
    };
    let value = session
        .run_page_script(
            session::App::Personal,
            PERSONAL_PRESS_MIC_JS,
            &serde_json::json!({ "press": press, "shown": shown }),
            true,
        )
        .await
        .map_err(|error| ProviderError::new(error.to_string()))?;
    let flag = |key: &str| value.get(key).and_then(serde_json::Value::as_bool) == Some(true);
    if flag("pressed") || flag("already") {
        Ok(())
    } else {
        Err(ProviderError::new(
            "Personal page shows no mic control for this Call",
        ))
    }
}
