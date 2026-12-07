# 03: Consumer-Participant in Org-Conversations bekommt das Personal-Foto

**What to build:** Ein Consumer-**Participant** (`8:live:`) in einer Teams-Org-**Conversation**, etwa eine federated Direct mit Dan Sample, zeigt dasselbe **Avatar** wie in Teams Personal. Der **Hub** reiht ihn gegen den ersten verbundenen Teams-Personal-**Account** ein, nicht gegen den Org-**Account** der **Conversation**. Ohne Teams-Personal-**Account** bleibt er still beim Monogramm: keine Schleife, kein Marker, kein Org-Abruf mit Silhouette.

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/avatars.rs`

**Status:** done

- [x] **Hub** (`HubController`): Ein `8:live:`-Direct-**Participant** in einer Teams-Org-**Conversation** wird bei verbundenem Teams-Personal-**Account** gegen diesen eingereiht, und die Org-Zeile löst zum gespeicherten Foto auf.
- [x] **Hub** (`HubController`): Ist kein Teams-Personal-**Account** konfiguriert oder verbunden, wird derselbe **Participant** weder gegen Org noch gegen Personal eingereiht, und es entsteht kein Negativ-Marker.
- [x] **Hub** (`HubController`): Fällt die Personal-**Session** weg, bleiben bereits gespeicherte Fotos auf Org- und Personal-Zeilen sichtbar.
- [x] **Hub** (`HubController`): Zwei verschiedene MRIs desselben Menschen (z. B. `8:live:joe_…` und `8:live:.cid.…`) werden je für sich eingereiht und aufgelöst. Es wird nichts zusammengeführt.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- 2026-12-07 (Implementierung): `personal_avatar_supplier` fällt wie `org_avatar_supplier` auf den ersten verbundenen Teams-Personal-**Account** zurück (gemeinsamer Helfer `connected_avatar_supplier`). Tests in `crates/xbabel-app/src/controller/tests/avatars_personal_in_org.rs`, mit dem echten Personal-Provider aus `avatars_personal.rs` (geskripteter `teams.live.com`-Transport, kein Test-Double des Fetchers):
  - Box 1: `hub_queues_consumer_participant_of_org_direct_against_connected_personal_account` (RED vor dem Fix: nichts eingereiht).
  - Box 2: `hub_leaves_consumer_participant_of_org_direct_unqueued_without_a_personal_account` (nur Org konfiguriert) und `hub_queues_consumer_participant_of_org_direct_only_once_a_personal_session_connects` (Personal `Offline`, kein Marker, danach eingereiht). Beide waren schon grün; eine Mutation (Personal-Lieferant fällt auf Org zurück) macht beide rot.
  - Box 3: `hub_keeps_stored_consumer_photos_on_org_and_personal_rows_after_the_personal_session_drops`.
  - Box 4: `hub_queues_and_resolves_two_consumer_mris_of_one_person_each_on_its_own` (`8:live:.cid.…` in Personal, `8:live:dan_sample` in Org: zwei Schlüssel, zwei Abrufe, verschiedene Bytes pro Zeile).
