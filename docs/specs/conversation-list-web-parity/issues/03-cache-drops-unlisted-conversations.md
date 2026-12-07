# 03: Der Cache vergisst, was der Provider nicht mehr liefert

**What to build:** Liefert der **Provider** eine **Conversation** nicht mehr (Personal-Snapshot, Org-Liste nach dem Archiv-Durchlauf), entfernt der **Hub** sie aus der Liste **und** aus dem Store. Nach einem Neustart aus demselben Store bleibt sie weg (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/chats/chat_list.rs`

**Status:** ready-for-agent

- [ ] **Hub** (`HubController` + `SqliteHubStore`): Ein Personal-Snapshot ohne eine zuvor gecachte **Conversation** entfernt sie; ein neuer `HubController` auf demselben Store listet sie nicht.
- [ ] **Hub** (`HubController` + `SqliteHubStore`): Eine gecachte Org-**Conversation**, die der **Provider** nicht mehr liefert, ist nach dem Abgleich und einem Neustart aus demselben Store weg.
- [ ] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments
