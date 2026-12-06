# 01: Personal-1:1 klingelt im Hub

**What to build:** **Anrufen** in einem Personal-1:1 lädt die andere Seite mit derselben Audio-Einladung ein, die `teams.live.com` schickt, und die **Hub**-**Call**-Fläche zeigt Wählen. Ein eingehendes `progress` aus derselben **Session** erscheint im bestehenden **Hub**-Banner. Annehmen, Ablehnen und Auflegen laufen über diese Fläche. SkypeToken, TURN-Passwort und SDP bleiben in der Seite.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/personal_call.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `vendor/teams-engine/crates/calling/src/personal_signalling.rs`

**Status:** done

- [x] Hub: **Anrufen** auf einer Personal-1:1-**Conversation** zeigt Wählen auf der **Call**-Fläche, und ein eingehendes `progress` zeigt das bestehende Incoming-Banner mit Anrufer. Annehmen, Ablehnen und Auflegen ändern diesen **Call**. Eine Personal-Gruppen-**Conversation** startet keinen 1:1-**Call**. Ein Org-**Call** auf dem anderen **Account** bleibt stehen. Ohne diesen Transport bleibt der Wave-2-Hinweis, und es öffnet sich keine **MeetingStage**.
- [x] Provider: `place` posts `POST api.flightproxy.skype.com/api/v2/cpconv` mit `callInvitation.callModalities` Audio, `mediaContent.contentType` `application/sdp-ngc-1.0`, `conversationRequest.applicationType` TFL, `suppressDialout` false und Teilnehmern `8:live`. Ein leerer Body gilt nicht als Einladung. `progress` auf `cc/v1/incoming` wird zum eingehenden **Call**. Auflegen geht an `conv/…/leave`, nicht an die Org-`epconv`-Route. Rust-Resultat und Log enthalten kein SkypeToken, kein Cookie und kein TURN-Passwort.
- [x] Session: der bestehende Personal-**Session**-Attach (`start_personal_calling_trouter`) liefert diese Events. Der Test treibt diesen Attach bzw. den Transport, den der Attach einhängt, nicht nur einen Fetch-Helfer und nicht ein Test-Double, das `place` selbst implementiert.
- [x] Headless-Test an der Hub-Naht für Wählen, Banner, Annehmen, Ablehnen, Auflegen, Gruppen-**Conversation** und den stehenbleibenden Org-**Call**, und an der Provider-Naht für `cpconv`-Schlüssel, `progress`, `leave` und Geheimnis-Freiheit.

## Comments

2026-12-06: `place` schickt die `cpconv`-Audio-Einladung ohne SDP-Blob, ein Dial mit `8:live` hängt die MRI an `participants.to`, und `ingest_incoming_progress` wird zum Hub-Banner. Der Trouter behält den letzten Frame in der Seite. Noch offen: der Frame wird nicht in den Hub gelesen, leere `conv`/`cc`-Posts laufen weiter mit, Gruppen-**Conversation** und der stehenbleibende Org-**Call** haben in diesem Slice keinen neuen Test. Status bleibt `ready-for-agent`.

2026-12-06: Der Personal-Trouter gibt den letzten `progress`-Frame an den Hub-Banner. `place` postet nur die `cpconv`-Audio-Einladung. Annehmen, Ablehnen und Auflegen laufen über den Live-Transport. Eine Gruppen-**Conversation** startet keinen 1:1, ein Org-**Call** auf dem anderen **Account** bleibt stehen.
