# 40: `msteams:` links from other applications

**What to build:** A Teams link clicked in another application opens in xbabel. xbabel registers for `msteams:` links, and a second start hands the link to the running **Hub**. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 16](16-owner-decisions.md)).

**Blocked by:** the Today loop on `main`

**Touches:** `crates/xbabel-app/src/main.rs`, a new file for the hand-over, `crates/xbabel-app/src/controller/stream_links.rs`, the desktop file and the PKGBUILD

**Status:** ready-for-agent

**Upstream:** `3a639aad`

- [ ] An `msteams:` link is read into the same target as the `https` Teams link of tickets 13 and later; anything else in the scheme is refused.
- [ ] A second start with a link hands it to the running **Hub** over a socket only this user can open, and ends. Without a running **Hub** it starts one and opens the link.
- [ ] **Hub**: a message or **Conversation** link opens that stream. A meeting link shows the meeting and waits for a click; a link never joins, calls or sends by itself.
- [ ] **Hub**: a link for an unknown **Account** or **Conversation** leaves the open surface and shows a notice.
- [ ] The desktop file offers the scheme. Installing does not take the scheme away from another application; the user chooses.
- [ ] A link never goes to the log.
