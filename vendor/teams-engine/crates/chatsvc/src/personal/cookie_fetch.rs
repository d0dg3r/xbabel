//! Page-fetch transport for personal chatsvc/CSA on `teams.live.com`.
//!
//! Runs inside the Personal tab via [`session::Session::run_page_script`] (no Graph acquire
//! gate). The page script calls consumer authz with an in-page MSAL bearer, then attaches
//! `X-Skypetoken` for chatsvc/CSA. SkypeToken and bearers stay in the page; Rust only sees
//! status and JSON bodies (ADR 0027).

use session::{ApiResponse, App, Request, Session};

use crate::error::{Error, Result};
use crate::messages::MessageTransport;
use crate::pins::transport::{skype_fetch_answer, skype_fetch_args};

const PERSONAL_COOKIE_FETCH: &str = include_str!("../../assets/personal_cookie_fetch.js");

/// Chat stays on `teams.live.com`. Signalling is Skype flightproxy `cpconv`, `conv`, and `cc`.
/// TURN is the `edge.skype.com` trap route. Org `epconv` is not on this list.
fn personal_page_fetch_allowed(url: &str) -> bool {
    url.starts_with("https://teams.live.com/")
        || is_personal_turn_url(url)
        || is_personal_signalling_url(url)
}

fn is_personal_turn_url(url: &str) -> bool {
    url == "https://edge.skype.com/trap/tokens"
        || url.starts_with("https://edge.skype.com/trap/tokens?")
}

fn is_personal_signalling_url(url: &str) -> bool {
    if url == "https://api.flightproxy.skype.com/api/v2/cpconv"
        || url.starts_with("https://api.flightproxy.skype.com/api/v2/cpconv?")
    {
        return true;
    }
    let Some(path) = url.strip_prefix("https://api.flightproxy.skype.com/api/v2/cp/") else {
        return false;
    };
    // A `cpconv` answer names the **Call**'s regional `conv` backend, e.g.
    // `conv-euno-06-prod-aks.conv.skype.com`; leave and mute go there through flightproxy.
    let backend = path.split('/').next().unwrap_or_default();
    (is_conv_host(backend) && path[backend.len()..].starts_with("/conv/"))
        || path.starts_with("cc.skype.com/cc/v1/")
}

/// `conv.skype.com` or a regional backend under it. Same rule as
/// `calling::personal_signalling::is_conv_host`, which builds the routed links.
fn is_conv_host(host: &str) -> bool {
    host.bytes().all(|byte| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'.' || byte == b'-'
    }) && !host.starts_with('.')
        && !host.contains("..")
        && (host == "conv.skype.com" || host.ends_with(".conv.skype.com"))
}

pub struct PersonalCookieTransport {
    session: Session,
}

impl PersonalCookieTransport {
    pub fn new(session: &Session) -> Self {
        PersonalCookieTransport {
            session: session.clone(),
        }
    }
}

impl MessageTransport for PersonalCookieTransport {
    async fn send(&self, request: Request) -> Result<ApiResponse> {
        if !session::trusted_url::may_carry_credentials(&request.url) {
            return Err(Error::UnexpectedAnswer(format!(
                "refusing personal page-fetch to {}",
                request.url
            )));
        }
        if !personal_page_fetch_allowed(&request.url) {
            return Err(Error::UnexpectedAnswer(format!(
                "personal page-fetch is limited to teams.live.com, got {}",
                request.url
            )));
        }
        let answer = self
            .session
            .run_page_script(
                App::Personal,
                PERSONAL_COOKIE_FETCH,
                &skype_fetch_args(&request),
            )
            .await
            .map_err(|error| Error::UnexpectedAnswer(error.to_string()))?;
        Ok(skype_fetch_answer(answer))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn skype_fetch_args_shape_is_reused() {
        let request = Request::get("https://teams.live.com/api/csa/api/v3/teams/users/me/updates");
        let args = skype_fetch_args(&request);
        assert_eq!(args["method"], json!("GET"));
        assert!(args["url"].as_str().unwrap().contains("/api/csa/"));
    }

    #[test]
    fn binary_request_carries_the_binary_flag_into_the_page_script() {
        let photo = Request::binary_get(
            "https://teams.live.com/api/mt/beta/users/8:live:ada/profilepicturev2?size=HR64x64",
        );
        assert_eq!(skype_fetch_args(&photo)["binary"], json!(true));

        let listing = Request::get("https://teams.live.com/api/csa/api/v3/teams/users/me/updates");
        assert!(
            skype_fetch_args(&listing).get("binary").is_none(),
            "JSON requests keep their page-script arguments unchanged"
        );
    }

    #[test]
    fn binary_page_answer_keeps_the_session_binary_get_shape() {
        let answer = skype_fetch_answer(json!({
            "status": 200,
            "retryAfter": null,
            "body": {"base64": "UE5HIQ==", "contentType": "image/jpeg"},
        }));
        assert_eq!(answer.status, 200);
        assert_eq!(
            answer.body,
            json!({"base64": "UE5HIQ==", "contentType": "image/jpeg"})
        );
    }

    #[test]
    fn photo_proxy_stays_inside_the_personal_allow_list() {
        assert!(personal_page_fetch_allowed(
            "https://teams.live.com/api/mt/beta/users/8:live:ada/profilepicturev2?size=HR64x64"
        ));
        assert!(
            !personal_page_fetch_allowed(
                "https://substrate.office.com/profile/v1.0/users/cid:ADA/image/$value"
            ),
            "substrate imageUri is never fetched directly"
        );
    }

    #[test]
    fn personal_page_fetch_allows_the_cpconv_audio_invitation() {
        assert!(
            personal_page_fetch_allowed("https://api.flightproxy.skype.com/api/v2/cpconv"),
            "place posts the audio invitation here"
        );
        assert!(
            !personal_page_fetch_allowed(
                "https://api-emea.flightproxy.teams.microsoft.com/api/v2/epconv"
            ),
            "Org epconv stays off the Personal page"
        );
    }

    #[test]
    fn personal_page_fetch_allows_the_calls_regional_conv_backend() {
        assert!(personal_page_fetch_allowed(
            "https://api.flightproxy.skype.com/api/v2/cp/conv-euno-06-prod-aks.conv.skype.com/conv/CALL-1/leave"
        ));
        assert!(personal_page_fetch_allowed(
            "https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/CALL-1/leave"
        ));
        for refused in [
            "https://api.flightproxy.skype.com/api/v2/cp/evil.example/conv/1/leave",
            "https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com.evil.example/conv/1",
            "https://api.flightproxy.skype.com/api/v2/cp/x.conv.skype.com/other/1",
        ] {
            assert!(!personal_page_fetch_allowed(refused), "{refused}");
        }
    }
}
