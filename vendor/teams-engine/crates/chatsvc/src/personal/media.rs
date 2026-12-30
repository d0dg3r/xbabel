//! Personal Teams Free file attachment download through the personal page.

use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use session::trusted_url::trusted_https_url;
use session::{App, Session};

use super::cookie_fetch::PERSONAL_COOKIE_FETCH;

use crate::error::{Error, Result};
use crate::links::AMS_OBJECT_HOSTS;
use crate::messages::ensure_success;
use crate::pins::transport::skype_fetch_answer;

/// Extra allowance for personal file downloads over the default page-script timeout.
const FILE_DOWNLOAD_ALLOWANCE: Duration = Duration::from_secs(120);
/// Upper bound for page-fetched binary attachments buffered over CDP.
const FILE_DOWNLOAD_MAX_BYTES: usize = 50 * 1024 * 1024;

fn is_ams_object_url(url: &str) -> bool {
    trusted_https_url(url, &AMS_OBJECT_HOSTS)
        .is_some_and(|parsed| parsed.path().starts_with("/v1/objects/"))
}

fn is_safe_ams_segment(segment: &str) -> bool {
    if segment.is_empty() || matches!(segment, "." | "..") {
        return false;
    }
    let lower = segment.to_ascii_lowercase();
    !lower.contains("%2f") && !lower.contains("%5c") && !lower.contains("%2e")
}

/// Resolves a personal file attachment URL to a canonical, trusted AMS object URL that accepts
/// `Authorization: skype_token …` in the personal tab. A bare `/v1/objects/{id}` URL is
/// normalized to its `/views/original` view; otherwise only `/v1/objects/{id}/{views,content}/{name}`
/// paths are accepted. Query and fragment are dropped: the sender of a message writes them.
pub fn personal_file_url(url: &str) -> Option<String> {
    if !is_ams_object_url(url) {
        return None;
    }
    let raw_lower = url.to_ascii_lowercase();
    if raw_lower.contains("%2e") || raw_lower.contains("%2f") || raw_lower.contains("%5c") {
        return None;
    }
    let mut parsed = url::Url::parse(url).ok()?;
    parsed.set_query(None);
    parsed.set_fragment(None);
    let rest = parsed.path().strip_prefix("/v1/objects/")?;
    let segments: Vec<&str> = rest.split('/').collect();
    match segments.as_slice() {
        [id] | [id, ""] if is_safe_ams_segment(id) => {
            parsed.set_path(&format!("/v1/objects/{id}/views/original"));
            Some(parsed.into())
        }
        [id, "views" | "content", name] if is_safe_ams_segment(id) && is_safe_ams_segment(name) => {
            Some(parsed.into())
        }
        _ => None,
    }
}

/// Downloads a personal AMS file attachment inside the personal tab using the page's consumer
/// SkypeToken (never returned to Rust).
pub async fn download_file(session: &Session, url: &str) -> Result<Vec<u8>> {
    download_file_up_to(session, url, FILE_DOWNLOAD_MAX_BYTES).await
}

/// [`download_file`] for a caller with its own size limit. The page stops reading at `max_bytes`
/// and answers 413.
pub async fn download_file_up_to(
    session: &Session,
    url: &str,
    max_bytes: usize,
) -> Result<Vec<u8>> {
    let Some(target) = personal_file_url(url) else {
        return Err(Error::UnexpectedAnswer(
            "personal account file download is only supported for Teams/AMS file links".into(),
        ));
    };
    let args = json!({
        "url": target,
        "method": "GET",
        "headers": {},
        "binary": true,
        "authMode": "skype_token",
        "maxBytes": max_bytes,
        "timeoutMs": FILE_DOWNLOAD_ALLOWANCE.as_millis().saturating_sub(5_000),
    });
    let answer = session
        .run_page_script(App::Personal, &PERSONAL_COOKIE_FETCH, &args, false)
        .await?;
    let answer = skype_fetch_answer(answer);
    ensure_success(&answer)?;
    decode_file_bytes(&answer.body)
}

fn decode_file_bytes(body: &Value) -> Result<Vec<u8>> {
    let encoded = body
        .get("base64")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::UnexpectedAnswer("missing file payload".into()))?;
    STANDARD
        .decode(encoded.as_bytes())
        .map_err(|error| Error::UnexpectedAnswer(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::{
        FILE_DOWNLOAD_MAX_BYTES, PERSONAL_COOKIE_FETCH, decode_file_bytes, download_file,
        personal_file_url,
    };
    use crate::error::Error;

    #[test]
    fn personal_file_url_normalizes_bare_ams_objects_and_rejects_untrusted_links() {
        let view = "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/original";
        assert_eq!(personal_file_url(view).as_deref(), Some(view));
        let content = "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/content/original";
        assert_eq!(personal_file_url(content).as_deref(), Some(content));
        let asyncgw =
            "https://de-prod.asyncgw.teams.microsoft.com/v1/objects/0-weu-d1-abc/views/original";
        assert_eq!(personal_file_url(asyncgw).as_deref(), Some(asyncgw));
        assert_eq!(
            personal_file_url("https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc").as_deref(),
            Some(view)
        );
        assert_eq!(
            personal_file_url("https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/").as_deref(),
            Some(view)
        );
        for rejected in [
            "https://eu-api.asm.skype.com/v1/objects/",
            "http://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/original",
            "https://evil.example/v1/objects/0-weu-d1-abc/views/original",
            "https://1drv.ms/b/s!example",
            "https://contoso.sharepoint.com/sites/demo/plan.pdf",
        ] {
            assert_eq!(personal_file_url(rejected), None, "{rejected}");
        }
    }

    #[test]
    fn decode_file_bytes_requires_base64_and_allows_empty_files() {
        assert_eq!(
            decode_file_bytes(
                &serde_json::json!({"base64": "aGVsbG8=", "contentType": "text/plain"})
            )
            .unwrap(),
            b"hello"
        );
        assert_eq!(
            decode_file_bytes(&serde_json::json!({"base64": ""})).unwrap(),
            b""
        );
        assert!(decode_file_bytes(&serde_json::json!({})).is_err());
        assert!(decode_file_bytes(&serde_json::json!({"base64": "not valid base64!!!"})).is_err());
    }

    #[tokio::test]
    async fn download_file_fetches_binary_through_personal_tab() {
        use std::sync::{Arc, Mutex};

        use base64::Engine as _;
        use base64::engine::general_purpose::STANDARD;
        use serde_json::json;
        use session::{BoxFuture, Diagnosis, OpenedTab, SessionConfig, TabChannel, Transport};

        struct PersonalTab {
            seen_expression: Arc<Mutex<Option<String>>>,
            reply: serde_json::Value,
        }

        impl Transport for PersonalTab {
            fn check(&self) -> BoxFuture<'_, session::Result<()>> {
                Box::pin(async { Ok(()) })
            }

            fn open(
                &self,
                app: session::App,
                events: bool,
            ) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
                assert_eq!(app, session::App::Personal);
                let mut tab = TabChannel::new(events);
                let seen = self.seen_expression.clone();
                let reply = self.reply.clone();
                Box::pin(async move {
                    tokio::spawn(async move {
                        while let Some(call) = tab.commands.recv().await {
                            *seen.lock().unwrap() =
                                call.params["expression"].as_str().map(str::to_owned);
                            call.respond(Ok(json!({"result": {"value": reply}})));
                        }
                    });
                    Ok(Some((tab.control, tab.events)))
                })
            }

            fn wake(&self, _: session::App) -> BoxFuture<'_, session::Result<()>> {
                Box::pin(async { Ok(()) })
            }

            fn diagnose(
                &self,
                _: &'static [session::App],
            ) -> BoxFuture<'_, session::Result<Diagnosis>> {
                Box::pin(async { Ok(Diagnosis::default()) })
            }
        }

        let seen = Arc::new(Mutex::new(None));
        let session = session::Session::with_transport(
            Arc::new(PersonalTab {
                seen_expression: seen.clone(),
                reply: json!({
                    "status": 200,
                    "body": {
                        "base64": STANDARD.encode(b"pdf-bytes"),
                        "contentType": "application/pdf",
                    }
                }),
            }),
            SessionConfig::for_personal(),
        )
        .await
        .unwrap();

        let bytes = download_file(
            &session,
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc",
        )
        .await
        .unwrap();
        assert_eq!(bytes, b"pdf-bytes");
        let expression = seen.lock().unwrap().clone().unwrap();
        assert!(expression.contains("/v1/objects/0-weu-d1-abc/views/original"));
        assert!(expression.contains(r#""authMode":"skype_token""#));
        assert!(expression.contains(r#""binary":true"#));
        assert!(expression.contains(&format!(r#""maxBytes":{FILE_DOWNLOAD_MAX_BYTES}"#)));

        let unsupported = download_file(&session, "https://1drv.ms/b/s!example")
            .await
            .unwrap_err();
        assert!(unsupported.to_string().contains("personal account"));
    }

    #[test]
    fn personal_file_url_rejects_malformed_and_non_media_subpaths() {
        for rejected in [
            "https://eu-api.asm.skype.com/v1/objects//views/original",
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/",
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/permissions",
            "https://eu-api.asm.skype.com/v1/objects/%2e%2e/views/original",
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/original/extra",
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/%2e%2e",
        ] {
            assert_eq!(personal_file_url(rejected), None, "{rejected}");
        }
        assert!(PERSONAL_COOKIE_FETCH.contains("args.maxBytes"));
    }

    #[tokio::test]
    async fn download_file_propagates_non_2xx_http_status() {
        use std::sync::Arc;

        use serde_json::json;
        use session::{BoxFuture, Diagnosis, OpenedTab, SessionConfig, TabChannel, Transport};

        struct FailingTab;

        impl Transport for FailingTab {
            fn check(&self) -> BoxFuture<'_, session::Result<()>> {
                Box::pin(async { Ok(()) })
            }

            fn open(
                &self,
                app: session::App,
                events: bool,
            ) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
                assert_eq!(app, session::App::Personal);
                let mut tab = TabChannel::new(events);
                Box::pin(async move {
                    tokio::spawn(async move {
                        while let Some(call) = tab.commands.recv().await {
                            call.respond(Ok(json!({
                                "result": {
                                    "value": {
                                        "status": 404,
                                        "body": "not found",
                                    }
                                }
                            })));
                        }
                    });
                    Ok(Some((tab.control, tab.events)))
                })
            }

            fn wake(&self, _: session::App) -> BoxFuture<'_, session::Result<()>> {
                Box::pin(async { Ok(()) })
            }

            fn diagnose(
                &self,
                _: &'static [session::App],
            ) -> BoxFuture<'_, session::Result<Diagnosis>> {
                Box::pin(async { Ok(Diagnosis::default()) })
            }
        }

        let session =
            session::Session::with_transport(Arc::new(FailingTab), SessionConfig::for_personal())
                .await
                .unwrap();
        let error = download_file(
            &session,
            "https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/original",
        )
        .await
        .unwrap_err();
        assert!(matches!(
            error,
            Error::Session(session::Error::Api { status: 404, .. })
        ));
    }
}
