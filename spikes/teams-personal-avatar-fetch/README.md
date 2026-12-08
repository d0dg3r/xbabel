# Spike — Consumer-Avatare über die Teams-Personal-Seite

**PROTOTYPE. Throwaway. Not product code.** Ändert den **Hub** nicht.

## Frage

Kommt xbabel an echte Fotos von Consumer-Kontakten (`8:live:…`, Teams Personal), obwohl der Org-Weg (Graph + Org-MT `profilepicturev2`) für sie nur die Silhouette liefert und ein direkter substrate-Abruf per `curl` mit `x-proxyerrormessage: The network is busy` endet?

## Aufruf

Die laufende App hält eine angemeldete `teams.live.com`-Seite mit Debug-Port (Profil `teams-personal-<n>`).

```bash
# MRIs je Zeile in mris.txt, dann:
xargs -a mris.txt python3 -I spikes/teams-personal-avatar-fetch/probe.py <cdp-port>
# optional: DUMP_DIR=<dir> schreibt die geladenen Bilder zur Sichtprüfung
```

Die Ausgabe enthält Status, Content-Type, Bytegrößen und Token-*Ziele*, aber keine Token-Werte.

## Verdict (2026-12-07, ein Personal- und ein Org-Konto)

**Ja, über den MT-Proxy von Teams Personal, nicht über substrate direkt.**

| Weg | Ergebnis |
|---|---|
| `curl` auf substrate `imageUri`, beliebiger Anchor | `200`, 0 Bytes, `The network is busy` |
| Seiten-`fetch` direkt auf substrate `imageUri` (Cookies / LiveProfileCard-Bearer / SkypeToken) | CORS: `Failed to fetch` |
| Seiten-`fetch` `https://teams.live.com/api/mt/beta/users/{mri}/profilepicturev2?displayname={name}&imageUri={encoded substrate imageUri}&size=HR64x64`, `credentials: include` | `200 image/jpeg`, **echtes Foto** bei 4 von 4 Consumer-Kontakten |
| derselbe Proxy ohne `imageUri` | `404` oder vom Server erzeugtes Initialen-JPEG (1893 B) |

- Die `imageUri` kommt aus `fetchShortProfile` (`teams.live.com/api/mt/beta/users/fetchShortProfile`, SkypeToken + MT-Bearer). Ohne `imageUri` gibt es kein Foto.
- Teams lädt diese URL selbst als `<img src>`. Die Autorisierung kommt vom Cookie aus `POST/GET /api/mt/beta/imageauth/cookie`, das die Seite beim Start setzt. Die URL bleibt unter `teams.live.com`, also innerhalb der bestehenden Grenze von `PersonalCookieTransport`.
- **Org-Seite zum Vergleich:** Teams Org lädt `…/api/mt/emea/beta/users/{self}/profilepicturev2/{target-mri}?displayname=…`. Für die vier geprüften Consumer-Kontakte und ein Team liefert das nur farbige Initialen-Bilder. Teams Org zeigt diese Personen also selbst ohne Foto. Echte Fotos von Consumer-Kontakten gibt es nur über die Personal-Sitzung.

## Folgen für die Spec

1. Consumer-Avatar = Personal-Sitzung: `fetchShortProfile` → `imageUri` → MT-Proxy-Fetch im Seitenkontext (Cookie) → `AvatarCache`.
2. Leere `imageUri` → kein Abruf, lokales Monogramm (sonst Server-Initialen-JPEG).
3. Offen für `/grill-with-docs`: Darf die Personal-Sitzung Avatare für `8:live:`-Kontakte in **Org**-Chats liefern (konto-übergreifend, gleicher Cache-Schlüssel)?
