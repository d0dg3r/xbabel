# 40: `msteams:` links from other applications

**What to build:** A Teams link clicked in another application opens in xbabel. xbabel registers for `msteams:` links, and a second start hands the link to the running **Hub**. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 16](16-owner-decisions.md)).

**Blocked by:** the Today loop on `main`

**Touches:** `crates/xbabel-app/src/main.rs`, a new file for the hand-over, `crates/xbabel-app/src/controller/stream_links.rs`, the desktop file and the PKGBUILD

**Status:** done

**Upstream:** `3a639aad`

- [x] An `msteams:` link is read into the same target as the `https` Teams link of tickets 13 and later; anything else in the scheme is refused.
- [x] A second start with a link hands it to the running **Hub** over a socket only this user can open, and ends. Without a running **Hub** it starts one and opens the link.
- [x] **Hub**: a message or **Conversation** link opens that stream. A meeting link shows the meeting and waits for a click; a link never joins, calls or sends by itself.
- [x] **Hub**: a link for an unknown **Account** or **Conversation** leaves the open surface and shows a notice.
- [x] The desktop file offers the scheme. Installing does not take the scheme away from another application; the user chooses.
- [x] A link never goes to the log.

**Notes**

- The hand-over is `process_cmd/link_handover.rs`; the socket lies in a `0700` folder of the data directory.
- A meeting link fills the meeting-link field on **Calls**. «Beitreten» stays the user's click.
- A **Hub** that just started waits up to a minute for its lists before it says that it knows no such **Conversation**.
- The notice is a desktop notice without any part of the link, so it shows on every surface.
- The package registers the scheme as one choice. Where no other application offers it, the desktop may pick xbabel by itself.
- Not checked with a real browser click.
