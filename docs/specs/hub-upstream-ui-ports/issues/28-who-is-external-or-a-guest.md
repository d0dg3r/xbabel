# 28: Who is external, a guest, or not verified

**What to build:** In the **Lobby** and in the list of **Participant**s the **Hub** says who comes from another organisation, who is a guest, and who joined without an **Account** and could have typed any name. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call`, `crates/xbabel-app/src/ui_call_cockpit`

**Status:** ready-for-agent

**Upstream:** `a793a719`

- [ ] **Provider** seam: a **Participant** carries one of: own organisation, external, guest, not verified. An unknown case says nothing.
- [ ] **Call Cockpit**: the mark stands behind the name in the **Lobby** before «admit», and in the list of **Participant**s, in both languages.
- [ ] A name that ends in «(Extern)» by itself gets no such mark.
