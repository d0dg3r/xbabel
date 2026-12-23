use serde_json::Value;
use session::Session;
use url::Url;

pub const DEFAULT_RESOURCE: &str = "https://presence.teams.microsoft.com";
const PROXY_HOSTS: [&str; 6] = [
    "teams.cloud.microsoft",
    "teams.cloud.microsoft.mcas.ms",
    "teams.microsoft.com",
    "teams.microsoft.com.mcas.ms",
    "gov.teams.microsoft.us",
    "dod.teams.microsoft.us",
];
const DIRECT_DOMAIN: &str = "presence.teams.microsoft.com";
const GCC_DIRECT_DOMAIN: &str = "presence.gcc.teams.microsoft.com";
const US_GOV_DIRECT_DOMAIN: &str = "presence.teams.microsoft.us";
const GOV_DIRECT_DOMAIN: &str = "presence.gov.teams.microsoft.us";
const DOD_DIRECT_DOMAIN: &str = "presence.dod.teams.microsoft.us";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceEndpoint {
    pub base: String,
    pub resource: String,
}

impl Default for PresenceEndpoint {
    fn default() -> Self {
        PresenceEndpoint {
            base: format!("{DEFAULT_RESOURCE}/v1"),
            resource: DEFAULT_RESOURCE.to_owned(),
        }
    }
}

/// As Teams with `enableAfdPresenceEndpoint`: requests go to `regionGtms.presenceUPS` (the
/// `/ups/<region>/` proxy) with a token for `regionGtms.unifiedPresence`.
pub async fn resolve(session: &Session) -> PresenceEndpoint {
    crate::endpoints::resolve(session).await.presence
}

/// The ups proxy can answer 401 (40102) on reads where the presence host itself takes the
/// same token, seen on ups/emea even with teams own token. The host to try then, `None` when it
/// already went direct.
pub fn direct_after_refusal(refused: &PresenceEndpoint) -> Option<PresenceEndpoint> {
    direct(refused)
}

/// The host answered where the proxy refused: this tenant goes straight to the host, as before
/// the proxy, until the app restarts. Only after a answer, a dead login must not move the route
pub async fn keep_direct(session: &Session, refused: &PresenceEndpoint, direct: PresenceEndpoint) {
    log::warn!(
        "presence: proxy {} answers 401, going to {} directly",
        refused.base,
        direct.base
    );
    crate::endpoints::pin_presence(session, direct).await;
}

fn direct(endpoint: &PresenceEndpoint) -> Option<PresenceEndpoint> {
    let base = format!("{}/v1", endpoint.resource);
    (endpoint.base != base).then(|| PresenceEndpoint {
        base,
        resource: endpoint.resource.clone(),
    })
}

pub fn endpoint_from_answer(answer: &Value) -> Option<PresenceEndpoint> {
    let gtm = |key: &str| answer.get(key).and_then(Value::as_str).and_then(parse);
    let resource = match gtm("direct")? {
        Gtm::Direct(origin) => origin,
        Gtm::Proxy(_) => return None,
    };
    let base = match gtm("afd") {
        Some(Gtm::Proxy(proxy)) => proxy,
        _ => resource.clone(),
    };
    Some(PresenceEndpoint {
        base: format!("{base}/v1"),
        resource,
    })
}

enum Gtm {
    Proxy(String),
    Direct(String),
}

/// The bearer goes to this URL, so only the Teams proxy and Microsoft presence hosts pass.
fn parse(gtm: &str) -> Option<Gtm> {
    let url = Url::parse(gtm).ok()?;
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
    {
        return None;
    }
    let host = url.host_str()?;
    let path = url.path().trim_end_matches('/');
    if PROXY_HOSTS.contains(&host) && is_proxy_path(path) {
        Some(Gtm::Proxy(format!("https://{host}{path}")))
    } else if (host == DIRECT_DOMAIN
        || host == GCC_DIRECT_DOMAIN
        || host == US_GOV_DIRECT_DOMAIN
        || host == GOV_DIRECT_DOMAIN
        || host == DOD_DIRECT_DOMAIN
        || is_region_host(host)
        || is_gcc_region_host(host)
        || is_us_gov_region_host(host))
        && path.is_empty()
    {
        Some(Gtm::Direct(format!("https://{host}")))
    } else {
        None
    }
}

fn is_proxy_path(path: &str) -> bool {
    path.strip_prefix("/ups/").is_some_and(is_label)
}

fn is_region_host(host: &str) -> bool {
    host.strip_suffix(DIRECT_DOMAIN)
        .and_then(|prefix| prefix.strip_suffix('.'))
        .is_some_and(is_label)
}

fn is_gcc_region_host(host: &str) -> bool {
    host.strip_suffix(GCC_DIRECT_DOMAIN)
        .and_then(|prefix| prefix.strip_suffix('.'))
        .is_some_and(is_label)
}

fn is_us_gov_region_host(host: &str) -> bool {
    host.strip_suffix(US_GOV_DIRECT_DOMAIN)
        .and_then(|prefix| prefix.strip_suffix('.'))
        .is_some_and(is_label)
}

fn is_label(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn endpoint(base: &str, resource: &str) -> Option<PresenceEndpoint> {
        Some(PresenceEndpoint {
            base: base.to_owned(),
            resource: resource.to_owned(),
        })
    }

    #[test]
    fn the_proxy_is_called_with_a_token_for_the_regional_host() {
        let answer = json!({
            "afd": "https://teams.cloud.microsoft/ups/noam/",
            "direct": "https://noam.presence.teams.microsoft.com/",
        });
        assert_eq!(
            endpoint_from_answer(&answer),
            endpoint(
                "https://teams.cloud.microsoft/ups/noam/v1",
                "https://noam.presence.teams.microsoft.com"
            )
        );
    }

    #[test]
    fn a_refused_proxy_falls_back_to_the_token_host() {
        let proxy = endpoint(
            "https://teams.cloud.microsoft/ups/emea/v1",
            "https://presence.teams.microsoft.com",
        )
        .unwrap();
        assert_eq!(
            direct(&proxy),
            endpoint(
                "https://presence.teams.microsoft.com/v1",
                "https://presence.teams.microsoft.com"
            )
        );
        let regional = endpoint(
            "https://teams.cloud.microsoft/ups/noam/v1",
            "https://noam.presence.teams.microsoft.com",
        )
        .unwrap();
        assert_eq!(
            direct(&regional).unwrap().base,
            "https://noam.presence.teams.microsoft.com/v1"
        );
        // already direct: nothing to fall back to, so no loop
        assert_eq!(direct(&direct(&proxy).unwrap()), None);
        assert_eq!(direct(&PresenceEndpoint::default()), None);
    }

    #[test]
    fn without_a_proxy_the_regional_host_is_called_directly() {
        let answer = json!({"afd": null, "direct": "https://presence.teams.microsoft.com/"});
        assert_eq!(
            endpoint_from_answer(&answer),
            endpoint(
                "https://presence.teams.microsoft.com/v1",
                "https://presence.teams.microsoft.com"
            )
        );
    }

    #[test]
    fn no_regional_host_means_no_endpoint() {
        let answer = json!({"afd": "https://teams.cloud.microsoft/ups/noam/", "direct": null});
        assert_eq!(endpoint_from_answer(&answer), None);
        assert_eq!(
            endpoint_from_answer(&json!({"error": "authz_http_401"})),
            None
        );
    }

    #[test]
    fn foreign_or_odd_urls_are_refused() {
        for gtm in [
            "http://teams.cloud.microsoft/ups/noam/",
            "https://teams.cloud.microsoft/api/chatsvc/emea/",
            "https://teams.cloud.microsoft/ups/no/am/",
            "https://teams.cloud.microsoft:8443/ups/noam/",
            "https://evil.example/ups/noam/",
            "https://presence.teams.microsoft.com.evil.example/",
            "https://evilpresence.teams.microsoft.com/",
            "https://presence.teams.microsoft.com/other/",
            "https://user@presence.teams.microsoft.com/",
            "not a url",
        ] {
            assert!(parse(gtm).is_none(), "{gtm}");
        }
    }

    /// A signed-in user whose browser answers nothing, so discovery finds no endpoint.
    struct NoBrowser;

    impl session::Transport for NoBrowser {
        fn check(&self) -> session::BoxFuture<'_, session::Result<()>> {
            Box::pin(async { Ok(()) })
        }
        fn open(
            &self,
            _: session::App,
            _: bool,
        ) -> session::BoxFuture<'_, session::Result<Option<session::OpenedTab>>> {
            Box::pin(async { Ok(None) })
        }
        fn wake(&self, _: session::App) -> session::BoxFuture<'_, session::Result<()>> {
            Box::pin(async { Ok(()) })
        }
        fn diagnose(
            &self,
            _: &'static [session::App],
        ) -> session::BoxFuture<'_, session::Result<session::Diagnosis>> {
            Box::pin(async { Ok(session::Diagnosis::default()) })
        }
    }

    #[tokio::test(start_paused = true)]
    async fn the_direct_route_holds_for_the_next_lookup() {
        let session = Session::with_transport(
            std::sync::Arc::new(NoBrowser),
            session::SessionConfig::default(),
        )
        .await
        .unwrap();
        let refused = resolve(&session).await;
        let direct = endpoint(
            "https://emea.presence.teams.microsoft.com/v1",
            "https://emea.presence.teams.microsoft.com",
        )
        .unwrap();
        keep_direct(&session, &refused, direct.clone()).await;
        assert_eq!(resolve(&session).await, direct);
    }
}
