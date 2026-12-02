# 01: Zwei Sessions aus den Bibliotheken

**What to build:** Org- und Personal-**Account** lassen sich gleichzeitig als **Session** aus den Bibliotheken `session`, `chatsvc` und `calling` bauen. Der Pin ist `58f5aec`, bis PR 171 auf `main` liegt. Neue Vertragsmethoden antworten bei alten **Provider**n mit «nicht unterstützt». Kein Token landet in Config, Log oder SQLite.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `session`, `chatsvc` und `calling` sind an einem Pin (`58f5aec`) in den Teams-**Provider** eingebunden.
- [ ] Ein Org-**Account** und ein Personal-**Account** können gleichzeitig eine **Session** halten.
- [ ] Neue Methoden an `ChatProvider`, `CallProvider` und `PresenceProvider` lassen bestehende **Provider** (Matrix, Slack, Talk, SIP, Plugins) mit einem klaren Unsupported-Fehler antworten.
- [ ] Kein Teams-Token, Cookie oder MSAL-Wert landet in Config, Log oder SQLite.
- [ ] Tests laufen ohne Browser und ohne Token auf der Platte.
