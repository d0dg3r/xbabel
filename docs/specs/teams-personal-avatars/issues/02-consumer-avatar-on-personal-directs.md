# 02: Consumer-Avatar in Personal-Direct-Conversations

**What to build:** Ein verbundener Teams-Personal-**Account** liefert das echte Foto von Consumer-**Participant**s (`8:live:`), und die Personal-Direct-**Conversation** zeigt es in der Chatliste und im Kopf der offenen **Conversation**. Der Ablauf durch alle Schichten:
- `fetchShortProfile` liefert `imageUri` und `displayName`.
- Ein binärer Seiten-Fetch auf den Teams-Personal-MT-Proxy `profilepicturev2` holt das Bild.
- Das Ergebnis landet im `AvatarCache` und wird auf der Zeile angezeigt.

Ohne `imageUri` gibt es keinen Abruf und es bleibt beim Monogramm, damit nie ein Initialen-Bild vom **Provider** erscheint. Ohne verbundene Personal-**Session** wird nichts eingereiht und kein Marker gesetzt. Das Foto kommt dann, sobald die **Session** verbunden ist.

Wire-Form aus dem [Spike](../../../../spikes/teams-personal-avatar-fetch/README.md):

```text
GET https://teams.live.com/api/mt/beta/users/{mri}/profilepicturev2
    ?displayname={displayName}&imageUri={imageUri, URL-encoded}&size={size}
fetch im Personal-Seitenkontext, credentials: include → 200 image/jpeg
```

**Blocked by:** 01

**Touches:** `vendor/teams-engine/crates/chatsvc/src/personal/cookie_fetch.rs`, `vendor/teams-engine/crates/chatsvc/assets/personal_cookie_fetch.js`, `vendor/teams-engine/crates/chatsvc/src/pins/transport.rs`, `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-teams/src/personal_profiles.rs` (neu), `crates/xbabel-app/src/controller/avatars.rs`

**Status:** done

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
- [x] **Live-Prüfung** gegen die laufende Personal-**Session**, mit dem Ergebnis im Ticket unter `## Comments` dokumentiert:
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
- 2026-12-07 (Live-Prüfung, laufende Personal-**Session**, CDP auf die `teams.live.com`-Seite): `fetchShortProfile` antwortete `200` mit `imageUri` für den geprüften Consumer-**Participant**. Ergebnisse, ohne Token-, Cookie- oder Personenwerte:
  - **Größe:** Der Proxy lieferte bei jeder Größe bis 240 px ein echtes JPEG in passender Größe: `HR64x64` (64×64, 6501 B), `HR96x96`, `HR120x120`, `HR196x196` und `HR240x240` (240×240, 41788 B). `PERSONAL_AVATAR_PHOTO_SIZE` steht deshalb auf `HR240x240`, wie die 240×240 des Org-Wegs.
  - **imageauth-Cookie:** Die Seite ruft beim Start selbst `/api/groups/v1/imageauth/cookie` und `/api/mt/beta/imageauth/cookie` auf, nach etwa 0,6 s und 0,75 s. Ein Abruf nur mit Cookie (`credentials: include`, ohne Header) gab `200 image/jpeg`. Das Cookie ist also vor dem ersten Abruf des **Hub**s gesetzt.
  - **SkypeToken-Header:** Die Antworten waren gleich. Geprüft wurden drei Varianten: nur Cookie, Cookie mit `X-Skypetoken`, und Cookie mit `X-Skypetoken` und MT-Bearer, so wie `personal_cookie_fetch.js` heute `/api/mt/` sendet. Alle gaben `200` mit denselben Bytes und demselben FNV-Hash, bei `HR64x64` und bei `HR240x240`. Der Binär-Pfad behält deshalb die vorhandenen Header, eine Sonderbehandlung ist nicht nötig.
- 2026-12-07 (Review-Fixes, `ticket/teams-personal-avatars-review`):
  - Fehlendes Profil: Antwortet `fetchShortProfile` mit `200`, aber ohne Eintrag für die abgefragte MRI, ist das jetzt ein Fehler (Backoff, kein Marker), nicht mehr «kein Foto». Nur ein vorhandener Eintrag mit leerem `imageUri` ist `Ok(None)`. MRIs werden ohne Gross-/Kleinschreibung verglichen. Provider-Tests in `crates/xbabel-teams/tests/personal_avatar_photo.rs`: `personal_fetcher_fails_when_the_short_profile_does_not_list_the_participant`, `personal_fetcher_finds_the_participant_whatever_the_case_of_its_mri`.
  - Öffentliche Schicht: `xbabel_teams::personal_profiles` war ein öffentliches Modul. Es ist jetzt das private Kindmodul `personal_chat/profiles.rs` mit nur `pub(super)`-Einträgen; die Provider-Tests laufen weiter über `TeamsPersonalLibraryChat::avatar_photo_fetcher`. `personal_chat.rs` steht bei 1378 Zeilen (Decke angepasst), `docs/agents/code-matrix.md` nennt das Kindmodul in der Zeile Teams Personal Chat.
