# 03: Der Cache vergisst, was der Provider nicht mehr liefert

**What to build:** Liefert der **Provider** eine **Conversation** nicht mehr (Personal-Snapshot, Org-Liste nach dem Archiv-Durchlauf), entfernt der **Hub** sie aus der Liste **und** aus dem Store. Nach einem Neustart aus demselben Store bleibt sie weg (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/chats/chat_list.rs`

**Status:** done

- [x] **Hub** (`HubController` + `SqliteHubStore`): Ein Personal-Snapshot ohne eine zuvor gecachte **Conversation** entfernt sie; ein neuer `HubController` auf demselben Store listet sie nicht.
- [x] **Hub** (`HubController` + `SqliteHubStore`): Eine gecachte Org-**Conversation**, die der **Provider** nicht mehr liefert, ist nach dem Abgleich und einem Neustart aus demselben Store weg.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- 2026-12-07: Hub-Tests in `crates/xbabel-app/src/controller/chats/tests/chat_list_cache.rs`: `personal_snapshot_without_a_cached_conversation_drops_it_from_the_store` (RED→GREEN), `org_list_without_a_cached_conversation_drops_it_from_the_store` (sofort grün über denselben Pfad; ohne den Fix rot, per Mutation geprüft).
- Ursache: `replace_account_conversations` ersetzte die Liste nur im Speicher und schrieb neue Zeilen in den Store, löschte aber keine. Nach jedem Neustart kamen veraltete Zeilen zurück, auch die leeren Org-Besprechungen, die der Provider schon nicht mehr liefert.
