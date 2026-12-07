# 02: Consumer-Avatar in Personal-Direct-Conversations

**What to build:** Ein verbundener Teams-Personal-**Account** liefert das echte Foto von Consumer-**Participant**s (`8:live:`), und die Personal-Direct-**Conversation** zeigt es in der Chatliste und im Kopf der offenen **Conversation**. Der Ablauf durch alle Schichten:
- `fetchShortProfile` liefert `imageUri` und `displayName`.
- Ein binärer Seiten-Fetch auf den Teams-Personal-MT-Proxy `profilepicturev2` holt das Bild.
- Das Ergebnis landet im `AvatarCache` und wird auf der Zeile angezeigt.

Ohne `imageUri` gibt es keinen Abruf und es bleibt beim Monogramm, damit nie ein Initialen-Bild vom **Provider** erscheint. Ohne verbundene Personal-**Session** wird nichts eingereiht und kein Marker gesetzt. Das Foto kommt dann, sobald die **Session** verbunden ist.

Wire-Form aus dem Spike (`spike/teams-personal-avatar-fetch`):

```text
GET https://teams.live.com/api/mt/beta/users/{mri}/profilepicturev2
    ?displayname={displayName}&imageUri={imageUri, URL-encoded}&size={size}
fetch im Personal-Seitenkontext, credentials: include → 200 image/jpeg
```

**Blocked by:** 01

**Touches:** `vendor/teams-engine/crates/chatsvc/src/personal/cookie_fetch.rs`, `vendor/teams-engine/crates/chatsvc/assets/personal_cookie_fetch.js`, `vendor/teams-engine/crates/chatsvc/src/pins/transport.rs`, `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-teams/src/personal_profiles.rs` (neu), `crates/xbabel-app/src/controller/avatars.rs`

**Status:** claimed

- [x] **Engine** (`chatsvc` Personal-Seiten-Fetch): Eine binäre Anfrage trägt das Binär-Flag in die Argumente des Seiten-Skripts. Eine binäre Antwort wird zu `{base64, contentType}`, also derselben Form wie bei `binary_get` der **Session**. JSON-Anfragen bleiben unverändert, die Allow-List (`teams.live.com`, flightproxy, trap) ebenfalls.
- [x] **Provider** (Teams Personal): `avatar_photo_fetcher(User, mri)` mit Fake-Transport. Erwartet werden:
  - `imageUri` vorhanden + Proxy `200` → Bild-Bytes und Content-Type;
  - leere `imageUri` → `None`, **ohne** Proxy-Anfrage;
  - Proxy `404` → `None`;
  - `401`/`5xx`/Transportfehler → `Err`.

  Die Proxy-URL trägt `displayname` und die URL-codierte `imageUri`.
- [x] **Provider** (Teams Personal): Der neue Code lebt in einer Nachbardatei, weil `personal_chat.rs` auf 1434 Zeilen eingefroren ist. Der vorhandene `fetchShortProfile`-Code wird in dieselbe Nachbardatei verschoben, sodass `personal_chat.rs` trotz der neuen Trait-Methode nicht wächst. Die Obergrenzen-Allowlist wird nur nach unten angepasst.
- [x] **Hub** (`HubController`): Ein `8:live:`-Direct-**Participant** in einer Teams-Personal-**Conversation** wird bei verbundenem Personal-**Account** gegen diesen eingereiht. `provider_avatar_fetcher` liefert den Fetcher des Personal-Providers, das Ergebnis wird übernommen, und die Chatlisten-Zeile sowie der Kopf der offenen **Conversation** lösen zum gespeicherten Pfad auf. Getestet wird mit einem Personal-Provider-Fixture, das den Fetcher wirklich implementiert, und nicht mit einem Test-Double der Methode.
- [x] **Hub** (`HubController`): Ist der Personal-**Account** nicht verbunden, wird nichts eingereiht und kein Marker gesetzt. Nach dem Wechsel auf `Connected` wird beim nächsten Durchlauf eingereiht.
- [x] **Hub** (`HubController`): Ein `Err` aus dem Personal-Fetcher führt zum 5-Minuten-Backoff ohne Negativ-Marker. `Ok(None)` setzt den 24h-Marker, und Refresh löscht ihn.
- [ ] **Live-Prüfung** gegen die laufende Personal-**Session**, mit dem Ergebnis im Ticket unter `## Comments` dokumentiert:
  - die größte `size`, die der Proxy bis 240 px liefert, und diese Größe dann verwenden;
  - ob das imageauth-Cookie in der fensterlosen **Session** vor dem ersten Abruf gesetzt ist;
  - ob der zusätzliche SkypeToken-Header die Antwort des Proxys verändert. Falls ja, sendet der binäre Pfad ohne diesen Header.
- [x] Keine SkypeToken-, Bearer- oder Cookie-Werte auf der Platte oder im Log.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- 2026-12-07 (Implementierung): Engine, Provider und Hub sind mit RED→GREEN-Tests an ihrer Seam belegt:
  - Engine: `binary_request_carries_the_binary_flag_into_the_page_script`, `binary_page_answer_keeps_the_session_binary_get_shape` und `photo_proxy_stays_inside_the_personal_allow_list` in `chatsvc` `personal/cookie_fetch.rs`.
  - Provider: `crates/xbabel-teams/tests/personal_avatar_photo.rs`. Der Test treibt `TeamsPersonalLibraryChat::avatar_photo_fetcher` über `PersonalChatsvcPageFetchTransport` mit einem nach URL geskripteten Transport. Fehlermeldungen enthalten nur den HTTP-Status, nie den Antwortinhalt.
  - Hub: `crates/xbabel-app/src/controller/tests/avatars_personal.rs`. Dort läuft der echte Personal-Provider über einen geskripteten `teams.live.com`-Transport, kein Test-Double von `avatar_photo_fetcher`.
  - `personal_chat.rs` schrumpft von 1434 auf 1379 Zeilen, weil der `fetchShortProfile`-Code nach `personal_profiles.rs` gezogen ist.
- **Live-Prüfung offen:** Die App lief beim Bau nicht, es gab also keine Personal-**Session** zum Prüfen. Die Proxy-Größe steht vorerst auf dem im Spike bewiesenen `HR64x64`, als eine Konstante `PERSONAL_AVATAR_PHOTO_SIZE` in `crates/xbabel-teams/src/personal_profiles.rs`. Offen sind noch:
  - die grösste `size` bis 240 px;
  - ob das imageauth-Cookie vor dem ersten Abruf gesetzt ist;
  - ob der zusätzliche SkypeToken-Header oder MT-Bearer die Proxy-Antwort verändert. Der Binär-Pfad sendet heute beide Header mit, wie jede `/api/mt/`-Anfrage.

  Das Ticket bleibt `claimed`, bis diese Prüfung hier dokumentiert ist.
