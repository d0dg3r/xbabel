//! `config.js` in the object-literal shape of jitsi-meet (meet.jit.si) names the deployment.

use xbabel_jitsi::deployment::{Deployment, from_config_js};

const MEET_JIT_SI_CONFIG_JS: &str = r#"
var subdomain = "<!--# echo var="subdomain" default="" -->";
if (subdomain) { subdomain = subdomain.substr(0,subdomain.length-1).split('.').join('_').toLowerCase() + '.'; }
var config = {
    hosts: {
        domain: 'meet.jit.si',
        // anonymousdomain: 'guest.example.com',
        anonymousdomain: 'guest.meet.jit.si',
        muc: 'conference.' + subdomain + 'meet.jit.si',
        focus: 'focus.meet.jit.si',
    },
    bosh: 'https://meet.jit.si/' + subdir + 'http-bind',
    websocket: 'wss://meet.jit.si/' + subdir + 'xmpp-websocket',
    websocketKeepAliveUrl: 'https://meet.jit.si/' + subdir + '_unlock',
};
"#;

#[test]
fn object_literal_config_js_names_the_guest_domain_muc_focus_and_websocket() {
    let found = from_config_js("https://meet.jit.si/XbabelWeekly", MEET_JIT_SI_CONFIG_JS);

    assert_eq!(
        found,
        Some(Deployment {
            login_domain: "guest.meet.jit.si".into(),
            muc: "conference.meet.jit.si".into(),
            focus: "focus.meet.jit.si".into(),
            websocket: "wss://meet.jit.si/xmpp-websocket?room=xbabelweekly".into(),
            room: "xbabelweekly".into(),
        })
    );
}

#[test]
fn a_page_without_hosts_domain_is_not_a_jitsi_config() {
    assert_eq!(
        from_config_js(
            "https://example.org/weekly",
            "<!doctype html><title>Not found</title>"
        ),
        None
    );
}
