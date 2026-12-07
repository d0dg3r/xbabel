# 04: Consumer-Avatar auf allen Flächen

**What to build:** Überall, wo ein Consumer-**Participant** (`8:live:`) auftaucht, erscheint dasselbe **Avatar** wie auf seiner Chatzeile:
- als Absender in Group- und **Channel**-Streams (nie das **Logo** der Group oder des **Channel**s);
- auf der Kamera-aus-Kachel und dem Chip im **Call** Cockpit;
- in der ungelesenen Spalte von **Today**;
- in **People**, wenn der **Participant** zu einer **Person** aufgelöst wird und keine andere Fotoquelle eines hat.

Absender und **Call**-**Participant**s mit bekannter `8:live:`-MRI werden gegen den Teams-Personal-**Account** eingereiht, nach derselben Lieferregel wie in 02/03.

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/avatars.rs`, `crates/xbabel-app/src/controller/today.rs`

**Status:** ready-for-agent

- [ ] **Hub** (`HubController`): Ein Absender mit `8:live:`-MRI in einem Group- oder **Channel**-Stream wird bei verbundenem Teams-Personal-**Account** eingereiht, und die Auflösung der Absenderzeile liefert sein Foto und nicht das **Logo**.
- [ ] **Hub** (`HubController`): Ein **Call**-**Participant** mit `8:live:`-MRI wird eingereiht, und Kachel und Chip im **Call** Cockpit lösen zum gespeicherten Foto auf.
- [ ] **Hub** (`HubController`): Die ungelesene Zeile in **Today** für eine Consumer-Direct löst zum selben Pfad auf wie die Chatzeile.
- [ ] **Hub** (`HubController`): Eine **Person**, deren E-Mail zu einer Consumer-Direct gehört, zeigt in **People** das gespeicherte **Participant**-Foto, wenn weder `Person.image` noch ein E-Mail-Avatar existiert.
- [ ] Reicht eine dieser Flächen das aufgelöste Bild noch nicht an die gemeinsame Avatar-Komponente weiter, nennt dieses Kriterium die betroffene `ui_*.rs`-Datei. Es bleibt offen, bis ein Test belegt, dass die Fläche die Controller-Funktion aufruft.
- [ ] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.
