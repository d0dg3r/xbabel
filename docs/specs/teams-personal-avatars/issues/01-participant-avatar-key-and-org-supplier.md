# 01: Arbeitsidentität in Personal-Conversations zeigt den Org-Avatar

**What to build:** Ein **Avatar** hängt am **Participant** und nicht mehr an der Org-Route (ADR-0032). Der **Hub** speichert und findet ihn unter einem neutralen Schlüssel aus der MRI. Welcher **Account** liefert, entscheidet die Art der MRI: Ein `8:orgid:`-**Participant** wird gegen den Teams-Org-**Account** der **Conversation** eingereiht, und taucht er in einer Personal-**Conversation** auf, gegen den ersten verbundenen Teams-Org-**Account**. Bots und andere MRI-Arten werden nie eingereiht. Sichtbar wird das so: Die eigene Work-Identität in einer Personal-Direct-**Conversation** zeigt dasselbe Foto wie auf der Org-Zeile. Consumer-**Participant**s (`8:live:`) folgen erst in Ticket 02.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/avatars.rs`, `crates/xbabel-teams/src/org_chat/org_photos.rs`

**Status:** ready-for-agent

- [ ] **Hub** (`HubController`): Ein `8:orgid:`-Direct-**Participant** in einer Teams-Personal-**Conversation** wird bei verbundenem Teams-Org-**Account** gegen diesen Org-**Account** eingereiht; ist kein Org-**Account** verbunden, wird er nicht eingereiht und bekommt keinen Negativ-Marker.
- [ ] **Hub** (`HubController`): Ein einmal gespeichertes Foto für eine MRI wird für die Org-Zeile und für die Personal-Zeile derselben MRI zum selben Pfad aufgelöst (neutraler Schlüssel, kein `teams-org:`-Präfix mehr für **Participant**-Avatare).
- [ ] **Hub** (`HubController`): Bot- und Service-MRIs (z. B. `28:…`) werden auf keinem **Account** eingereiht und bleiben Monogramm.
- [ ] **Hub** (`HubController`): Das bisherige Verhalten für Org-Direct-**Conversation**s bleibt grün (Einreihung, Ergebnis übernehmen, Refresh-Retry, Silhouette = kein Foto).
- [ ] Bestehende Org-Fotos im Cache unter dem alten Schlüssel werden nicht migriert. Sie werden einmal unter dem neuen Schlüssel neu geholt. Ein Test belegt, dass der alte Schlüssel nicht mehr gelesen wird.
- [ ] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.
