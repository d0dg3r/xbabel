# 03: Personal-CSA-Participant-E-Mail

**What to build:** Eine Personal-Direct übernimmt die E-Mail des anderen **Participant**s aus dem CSA-Member, wenn sie gesetzt ist. Personal bietet kein «Weitere laden…» an.

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/personal_chat.rs`

**Status:** ready-for-agent

- [ ] Der Personal-Teams-**Provider** setzt die Direct-**Participant**-E-Mail aus der CSA-Member-E-Mail des Gegenübers.
- [ ] Fehlt die E-Mail, bleibt das Feld leer. Es wird kein MRI und kein Platzhalter erfunden.
- [ ] Die Personal-Liste bleibt ein einzelner CSA-Snapshot ohne nächste Seite.
- [ ] Headless-Tests am Personal-**Provider** mit einem Fake-Transport decken Mapping und leeres Feld ab, ohne Browser und ohne Token auf der Platte.
