# 05: Live-Signalling und TURN

**What to build:** Derselbe Personal-1:1-**Call** aus den Tickets davor läuft über den Skype-flightproxy (`conv` und `cc`) und einen TURN-Grant, den die Personal-Seite mit einem SkypeToken holt. Work-IC3 wird dafür nicht benutzt. SkypeToken und TURN-Geheimnis bleiben in der Seite und landen nicht in Rust, Logs oder auf der Platte. Das Wave-2-Hinweis entfällt für diesen 1:1, sobald der Live-Transport hängt. Ohne ihn bleibt der Hinweis.

**Blocked by:** 04 — Ein Call pro Account

**Touches:** `vendor/teams-engine` (Personal-Page-Fetch und Calling), `crates/xbabel-teams` (Personal-Call-Transport)

**Status:** ready-for-agent

- [ ] Provider: ausgehendes Signalling geht an den Skype-flightproxy für `conv` und `cc`, nicht an die Org-`epconv`-Route.
- [ ] Provider: der TURN-Grant kommt per Page-Fetch mit SkypeToken. Die Antwortform ist realm, username und password. Rust speichert und loggt keines davon.
- [ ] Provider: der Page-Fetch darf die Personal-Signalling- und TURN-Hosts ansprechen und bleibt für Chat auf `teams.live.com`.
- [ ] Hub: mit hängendem Live-Transport zeigt **Anrufen** keinen Wave-2-Hinweis mehr. Ohne Transport bleibt der Hinweis, und es öffnet sich keine **MeetingStage**.
- [ ] Headless-Test an der Provider-Naht für Route, Token-Ebene und Geheimnis-Freiheit, und an der Hub-Naht für den Hinweis mit und ohne Live-Transport.
