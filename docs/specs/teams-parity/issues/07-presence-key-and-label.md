# 07: Presence key and activity label

**What to build:** A realtime user id and the stored participant id match after the org prefix is stripped and a live MRI is kept whole. The status word prefers an activity (in a call, away note) over plain availability. The Personal **Account** reports its own **Presence**.

**Blocked by:** 06

**Touches:** `crates/xbabel-teams/src/org_realtime.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-teams/src/personal_chat.rs`

**Status:** done

- [x] Hub: a realtime update keyed `8:orgid:` paints the row whose participant id is the bare id.
- [x] Provider: Personal account **Presence** returns the mapped status instead of NotResearched.
