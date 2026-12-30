//! Page-fetch transport for personal chatsvc/CSA on `teams.live.com`.
//!
//! Runs inside the Personal tab via [`session::Session::run_page_script`] (no Graph acquire
//! gate). The page script calls consumer authz with an in-page MSAL bearer, then attaches
//! `X-Skypetoken` for chatsvc/CSA. SkypeToken and bearers stay in the page; Rust only sees
//! status and JSON bodies (ADR 0027).

use std::sync::LazyLock;

use session::{ApiResponse, App, Request, Session};

use crate::error::{Error, Result};
use crate::messages::MessageTransport;
use crate::pins::transport::{skype_fetch_answer, skype_fetch_args};

pub(crate) static PERSONAL_COOKIE_FETCH: LazyLock<String> = LazyLock::new(|| {
    include_str!("../../assets/personal_cookie_fetch.js")
        .replace("__TOKEN_CACHE__", &session::TOKEN_CACHE_SCRIPT)
});

/// Chat stays on `teams.live.com`. Signalling is Skype flightproxy `conv` and `cc`; the page
/// places a **Call** itself, so Rust posts no `cpconv`.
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
    let Some(path) = url.strip_prefix("https://api.flightproxy.skype.com/api/v2/cp/") else {
        return false;
    };
    path.starts_with("conv.skype.com/conv/") || path.starts_with("cc.skype.com/cc/v1/")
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
                &PERSONAL_COOKIE_FETCH,
                &skype_fetch_args(&request),
                request.method != session::Method::Get,
            )
            .await?;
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
    fn personal_page_fetch_refuses_cpconv_now_that_the_page_places_the_call() {
        assert!(
            !personal_page_fetch_allowed("https://api.flightproxy.skype.com/api/v2/cpconv"),
            "the page builds its own invitation; Rust posts none (teams-personal-1to1-ring 04)"
        );
        assert!(
            !personal_page_fetch_allowed(
                "https://api-emea.flightproxy.teams.microsoft.com/api/v2/epconv"
            ),
            "Org epconv stays off the Personal page"
        );
    }
}
