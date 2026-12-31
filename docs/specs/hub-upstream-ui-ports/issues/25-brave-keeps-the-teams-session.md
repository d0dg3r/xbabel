# 25: Brave keeps the Teams Session

**What to build:** A Teams **Session** that runs in Brave renews itself after a day, as it does in Chromium. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/session.rs`

**Status:** ready-for-agent

**Upstream:** `e1a74dcc`

- [ ] `xbabel-teams`: before the browser starts, `Default/Preferences` of the **Account**'s own profile allows the Microsoft sign-in sites to use cookies inside the Teams page, and only there.
- [ ] What the browser and the user wrote stays, also a «block» for the same sites.
- [ ] A preferences file in an unknown shape is left as it is.
- [ ] No cookie and no token is read or written ([ADR-0004](../../../adr/0004-multi-account-contexts-and-auth.md)).

## Comments

- We already switch Chromium's own cookie block off (`ensure_third_party_cookies_allowed`). Upstream found that Brave blocks the renewal frame all the same.
