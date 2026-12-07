# 03: Consumer-Participant in Org-Conversations bekommt das Personal-Foto

**What to build:** Ein Consumer-**Participant** (`8:live:`) in einer Teams-Org-**Conversation**, etwa eine federated Direct mit Dan Sample, zeigt dasselbe **Avatar** wie in Teams Personal. Der **Hub** reiht ihn gegen den ersten verbundenen Teams-Personal-**Account** ein, nicht gegen den Org-**Account** der **Conversation**. Ohne Teams-Personal-**Account** bleibt er still beim Monogramm: keine Schleife, kein Marker, kein Org-Abruf mit Silhouette.

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/avatars.rs`

**Status:** ready-for-agent

- [ ] **Hub** (`HubController`): Ein `8:live:`-Direct-**Participant** in einer Teams-Org-**Conversation** wird bei verbundenem Teams-Personal-**Account** gegen diesen eingereiht, und die Org-Zeile löst zum gespeicherten Foto auf.
- [ ] **Hub** (`HubController`): Ist kein Teams-Personal-**Account** konfiguriert oder verbunden, wird derselbe **Participant** weder gegen Org noch gegen Personal eingereiht, und es entsteht kein Negativ-Marker.
- [ ] **Hub** (`HubController`): Fällt die Personal-**Session** weg, bleiben bereits gespeicherte Fotos auf Org- und Personal-Zeilen sichtbar.
- [ ] **Hub** (`HubController`): Zwei verschiedene MRIs desselben Menschen (z. B. `8:live:joe_…` und `8:live:.cid.…`) werden je für sich eingereiht und aufgelöst. Es wird nichts zusammengeführt.
- [ ] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.
