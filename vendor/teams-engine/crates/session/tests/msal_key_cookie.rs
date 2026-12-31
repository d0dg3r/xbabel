//! The MSAL cache key cookie name is public so a later Hub notice can read it.

#[test]
fn the_msal_key_cookie_name_is_the_one_msal_reads() {
    assert_eq!(session::msal_key::MSAL_KEY_COOKIE, "msal.cache.encryption");
}
