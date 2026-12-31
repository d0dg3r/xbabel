# 28: Who is external, a guest, or not verified

**What to build:** In the **Lobby** and in the list of **Participant**s the **Hub** says who comes from another organisation, who is a guest, and who joined without an **Account** and could have typed any name. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call`, `crates/xbabel-app/src/ui_call_cockpit`

**Status:** done

**Upstream:** `a793a719`

- [x] **Provider** seam: a **Participant** carries one of: own organisation, external, guest, not verified. An unknown case says nothing.
- [x] **Call Cockpit**: the mark stands behind the name in the **Lobby** before «admit», and in the list of **Participant**s, in both languages.
- [x] A name that ends in «(Extern)» by itself gets no such mark.

## Comments

- 2026-12-31: work accounts are looked up in the directory, once per start. The short profile knows the own organization and its guests, the federated one everybody else. Without an answer nothing is said, and the next **Call** asks again.
- The seam is one event with the origins by **Participant** id, not a field on `Participant`: the answer comes after the roster, and other **Provider**s know no such thing.
- The mark is a small framed label of its own. «(Extern)» typed into a name stays plain text beside it.
