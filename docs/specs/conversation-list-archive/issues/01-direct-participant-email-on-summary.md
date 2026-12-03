# 01: Direct-Participant-E-Mail auf der Summary

**What to build:** Eine **Conversation**-Zusammenfassung kann die E-Mail des anderen **Participant**s einer Direct tragen. Der Cache speichert sie mit und gibt sie beim Start wieder. Die Listen zeigen sie in diesem Ticket noch nicht.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-store/src/sqlite.rs`

**Status:** ready-for-agent

- [ ] Die **Conversation**-Zusammenfassung hat ein optionales Feld für die Direct-**Participant**-E-Mail. Gruppen und unbekannte Directs lassen es leer.
- [ ] SQLite speichert das Feld mit einem rückwärtskompatiblen Default und liest es beim Cache-Boot zurück.
- [ ] Bestehende Listen bleiben ohne Adresszeile, solange die Oberfläche das Feld noch nicht zeichnet.
- [ ] Headless-Tests am Store und an der Summary-Form belegen Roundtrip und leeren Default, ohne Browser und ohne Token auf der Platte.
