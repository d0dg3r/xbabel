# 01: Arbeitsidentität in Personal-Conversations zeigt den Org-Avatar

**What to build:** Ein **Avatar** hängt am **Participant** und nicht mehr an der Org-Route (ADR-0032). Der **Hub** speichert und findet ihn unter einem neutralen Schlüssel aus der MRI. Welcher **Account** liefert, entscheidet die Art der MRI: Ein `8:orgid:`-**Participant** wird gegen den Teams-Org-**Account** der **Conversation** eingereiht, und taucht er in einer Personal-**Conversation** auf, gegen den ersten verbundenen Teams-Org-**Account**. Bots und andere MRI-Arten werden nie eingereiht. Sichtbar wird das so: Die eigene Work-Identität in einer Personal-Direct-**Conversation** zeigt dasselbe Foto wie auf der Org-Zeile. Consumer-**Participant**s (`8:live:`) folgen erst in Ticket 02.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/avatars.rs`, `crates/xbabel-teams/src/org_chat/org_photos.rs`

**Status:** done

- [x] **Hub** (`HubController`): Ein `8:orgid:`-Direct-**Participant** in einer Teams-Personal-**Conversation** wird bei verbundenem Teams-Org-**Account** gegen diesen Org-**Account** eingereiht; ist kein Org-**Account** verbunden, wird er nicht eingereiht und bekommt keinen Negativ-Marker.
- [x] **Hub** (`HubController`): Ein einmal gespeichertes Foto für eine MRI wird für die Org-Zeile und für die Personal-Zeile derselben MRI zum selben Pfad aufgelöst (neutraler Schlüssel, kein `teams-org:`-Präfix mehr für **Participant**-Avatare).
- [x] **Hub** (`HubController`): Bot- und Service-MRIs (z. B. `28:…`) werden auf keinem **Account** eingereiht und bleiben Monogramm.
- [x] **Hub** (`HubController`): Das bisherige Verhalten für Org-Direct-**Conversation**s bleibt grün (Einreihung, Ergebnis übernehmen, Refresh-Retry, Silhouette = kein Foto).
- [x] Bestehende Org-Fotos im Cache unter dem alten Schlüssel werden nicht migriert. Sie werden einmal unter dem neuen Schlüssel neu geholt. Ein Test belegt, dass der alte Schlüssel nicht mehr gelesen wird.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- Implemented on `ticket/teams-personal-avatars-01`. Seam tests (`HubController`) in `crates/xbabel-app/src/controller/tests/avatars_participant.rs`:
  - `hub_queues_orgid_participant_of_personal_direct_against_connected_org_account`, `hub_leaves_orgid_participant_of_personal_direct_unqueued_and_unmarked_without_connected_org` (checkbox 1)
  - `hub_resolves_one_stored_participant_photo_to_the_same_path_on_org_and_personal_rows` (checkbox 2)
  - `hub_never_queues_bot_or_service_participants_and_keeps_their_monogram` (checkbox 3)
  - Wave 1 tests in `controller/tests/avatars.rs` stay green on the neutral key (checkbox 4)
  - `hub_no_longer_reads_participant_photos_under_the_old_teams_org_key` (checkbox 5)
- Neutral key and MRI canonicalisation: `xbabel_teams::participant_avatar::{participant_mri, participant_avatar_cache_key}` (`participant:<mri>`; a bare id maps to `8:orgid:<id>`, numeric MRI kinds such as `28:` map to `None`).
- `8:live:` Participants are no longer queued against Org (ADR-0032: Org cannot serve consumer photos). Tickets 02/03 add the Personal supplier.
- 2026-12-07 (Review-Fixes, `ticket/teams-personal-avatars-review`):
  - Supplier-Regel: Die Ersatz-**Account**-Suche («erstes verbundenes **Account** dieser Art») gilt nur noch, wenn das **Account** der **Conversation** (oder des **Call**s, des offenen Streams) nicht von der liefernden Art ist. Ist das eigene Org-**Account** offline, bleibt ein `8:orgid:`-**Participant** ungequeued und ohne Marker; ein anderer Org-Tenant hätte die Silhouette geliefert und 24 h Marker hinterlassen. Dasselbe gilt für `8:live:` in einer Personal-**Conversation** mit offline Personal-**Account**. Das kehrt den bewusst eingebauten Ersatz für ein offline eigenes Org aus den Notizen zu Ticket 01 um; kein bestehender Test hatte ihn festgeschrieben. Hub-Tests in `controller/tests/avatars_participant.rs`: `hub_leaves_orgid_participant_unqueued_while_its_own_org_account_is_offline`, `hub_leaves_live_participant_unqueued_while_its_own_personal_account_is_offline`. Kreuz-Fälle (`8:orgid:` in Personal, `8:live:` in Org) behalten den Ersatz und bleiben durch die Tests aus Ticket 01 und 03 gedeckt.
  - Org-Provider: `load_profile_photo_into_cache` beachtet `participant_mri(..) == None`. Ein Bot wie `28:…` gibt `Ok(None)` ohne Foto-Abruf und ohne `participant:28:`-Schlüssel. Provider-Test `load_profile_photo_into_cache_neither_fetches_nor_keys_bot_participants` in `crates/xbabel-teams/tests/org_photos.rs`.
