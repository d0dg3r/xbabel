//! Where a password or token may go (audit B4): only over https, or plain http to this
//! machine, and never to another origin than the one it was set up for.

/// Refusal for a plain-http URL to another machine: fixed, it never repeats the URL.
pub const PLAIN_HTTP_REFUSED: &str = "credentials go only over https or to this machine";
/// Refusal for a redirect or `href` that leaves the configured origin.
pub const OTHER_ORIGIN_REFUSED: &str = "the server pointed to another host; credentials stay put";

/// `true` when `url` may carry credentials: https, or http to a loopback host.
pub fn may_carry_credentials(url: &str) -> bool {
    let Ok(url) = url::Url::parse(url) else {
        return false;
    };
    match url.scheme() {
        "https" => true,
        "http" => is_loopback(&url),
        _ => false,
    }
}

fn is_loopback(url: &url::Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(name)) => name.eq_ignore_ascii_case("localhost"),
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

/// `true` when credentials sent to `from` may follow the server to `next`: `next` may carry
/// credentials, and it is the same origin, or an https host inside the parent domain of
/// `from`'s host (iCloud sends `caldav.icloud.com` on to `p42-caldav.icloud.com`).
pub fn may_follow(from: &str, next: &str) -> bool {
    if !may_carry_credentials(next) {
        return false;
    }
    if same_origin(from, next) {
        return true;
    }
    let (Ok(from), Ok(next)) = (url::Url::parse(from), url::Url::parse(next)) else {
        return false;
    };
    let (Some(url::Host::Domain(from_host)), Some(url::Host::Domain(next_host))) =
        (from.host(), next.host())
    else {
        return false;
    };
    let Some((_, parent)) = from_host.split_once('.') else {
        return false;
    };
    // A parent of one label ("com") would let any host in a top-level domain through.
    next.scheme() == "https"
        && parent.contains('.')
        && (next_host.eq_ignore_ascii_case(parent)
            || next_host
                .to_ascii_lowercase()
                .ends_with(&format!(".{}", parent.to_ascii_lowercase())))
}

/// `true` when both URLs share scheme, host and port.
pub fn same_origin(a: &str, b: &str) -> bool {
    match (url::Url::parse(a), url::Url::parse(b)) {
        (Ok(a), Ok(b)) => a.origin() == b.origin() && a.origin().is_tuple(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_may_carry_credentials() {
        assert!(may_carry_credentials("https://dav.example.org/cal/"));
    }

    #[test]
    fn plain_http_to_another_machine_may_not_carry_credentials() {
        assert!(!may_carry_credentials("http://dav.example.org/cal/"));
        assert!(!may_carry_credentials("http://localhost.example.org/"));
        assert!(!may_carry_credentials("ftp://dav.example.org/"));
        assert!(!may_carry_credentials("not a url"));
    }

    #[test]
    fn plain_http_to_this_machine_may_carry_credentials() {
        assert!(may_carry_credentials("http://localhost:5232/"));
        assert!(may_carry_credentials("http://127.0.0.1:8080/dav/"));
        assert!(may_carry_credentials("http://127.3.4.5/"));
        assert!(may_carry_credentials("http://[::1]:8080/"));
    }

    #[test]
    fn credentials_follow_within_the_same_origin() {
        assert!(may_follow(
            "https://dav.example.org/a/",
            "https://dav.example.org/b/"
        ));
        assert!(may_follow(
            "http://127.0.0.1:8080/a/",
            "http://127.0.0.1:8080/b/"
        ));
    }

    #[test]
    fn credentials_follow_an_https_host_inside_the_parent_domain() {
        assert!(may_follow(
            "https://caldav.icloud.com/",
            "https://p42-caldav.icloud.com/123/calendars/"
        ));
        assert!(may_follow(
            "https://caldav.icloud.com/",
            "https://icloud.com/"
        ));
    }

    #[test]
    fn credentials_never_follow_a_downgrade_or_a_foreign_host() {
        assert!(!may_follow(
            "https://dav.example.org/",
            "http://dav.example.org/"
        ));
        assert!(!may_follow(
            "https://caldav.icloud.com/",
            "http://p42-caldav.icloud.com/"
        ));
        assert!(!may_follow(
            "https://dav.example.org/",
            "https://evil.example.net/"
        ));
        assert!(!may_follow("https://icloud.com/", "https://evil.com/"));
        assert!(!may_follow(
            "https://dav.example.org/",
            "https://example.org.evil.net/"
        ));
        assert!(!may_follow("http://127.0.0.1:8080/", "http://127.0.0.1:1/"));
        assert!(!may_follow("https://10.0.0.5/", "https://10.0.0.6/"));
    }

    #[test]
    fn origins_differ_by_scheme_host_or_port() {
        assert!(same_origin(
            "https://a.example.org/x",
            "https://a.example.org:443/y"
        ));
        assert!(!same_origin(
            "https://a.example.org/",
            "http://a.example.org/"
        ));
        assert!(!same_origin(
            "https://a.example.org/",
            "https://b.example.org/"
        ));
        assert!(!same_origin(
            "https://a.example.org/",
            "https://a.example.org:8443/"
        ));
        assert!(!same_origin("https://a.example.org/", "garbage"));
    }
}
