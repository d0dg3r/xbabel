# 01: A partition per platform and host

**What to build:** `meeting_stage_partition` gives every non-Teams link a partition of its own platform and host, and uses the Talk **Account**'s partition only for its own host. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/browser.rs`

**Status:** done

- [x] `xbabel-core` `meeting_stage_partition`: Jitsi, Meet and Zoom links on a Teams **Account** get `jitsi-`, `meet-`, `zoom-<host>`, not the **Account**'s partition.
- [x] `xbabel-core` `meeting_stage_partition`: a Talk link from another host than the configured base URL gets `talk-<link host>`.
- [x] `xbabel-core` `meeting_stage_partition`: a link labelled Teams on a foreign host gets `web-<host>`.

## Comments

- 2026-12-14: RED: both partition tests (Jitsi got `teams-org-contoso`, a foreign Talk host got the Talk login). GREEN with `meeting_stage_partition` by site. The older test that let a proxy host share the Talk login now expects `talk-proxy-example-org`, and the app test for a busy **Session** partition now joins with a Teams link.
