# 03: Panic und Teams-Log am selben Strom

**What to build:** Ein Entwickler sieht eine Panic als **DiagnosticEvent**, auch wenn der aktive Filter `error` verwerfen würde, und der Prozess bricht danach trotzdem ab. Ein Panic-Payload ohne Text wird als Code `panic` aufgezeichnet, ohne diese Bytes. Eine `warn`-Zeile der Teams-Bibliothek erscheint im selben Zeilenformat. Eine `debug`-Zeile der Bibliothek fehlt bei der Standardstufe `warn`. Der Test liest den Auffang des Diagnostics-Moduls und startet kein Chromium.

**Blocked by:** 01: Geheimnisfreie Zeile im Test-Auffang

**Touches:** crates/xbabel-core/src/diagnostics.rs

**Status:** ready-for-agent

- [ ] Diagnostics-Modul: eine Panic wird aufgezeichnet, auch wenn der Filter `error` verwirft, und die Panic pflanzt sich fort.
- [ ] Diagnostics-Modul: ein nicht-textueller Panic-Payload wird Code `panic`, ohne diese Bytes.
- [ ] Diagnostics-Modul: eine `warn`-Zeile der Teams-Bibliothek erscheint als **DiagnosticEvent** bei der Standardstufe.
- [ ] Diagnostics-Modul: eine `debug`-Zeile der Teams-Bibliothek fehlt bei der Standardstufe.
