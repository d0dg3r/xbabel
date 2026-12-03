# 04: Hub-Start setzt den Strom ein

**What to build:** Der Prozess setzt Datei, stderr-Spiegel, Panic-Hook und das Teams-Log ein, bevor ein **Provider** startet. Ein Fehlschlag von `--check` und ein Fehlschlag von `--mcp` wird je ein **DiagnosticEvent** der Stufe `error`. Das MCP-Horcher-Banner bleibt, wie es ist. `config.toml`, **Settings** und der **InterfaceLanguage**-Katalog bekommen keinen Diagnose-Schalter und keine Diagnose-Zeile. Der Test prüft diese Startfunktion und das Diagnostics-Modul, nicht die Hub-Oberfläche.

**Blocked by:** 02: Rotierende Datei und stderr, 03: Panic und Teams-Log am selben Strom

**Touches:** crates/xbabel-app/src/main.rs

**Status:** ready-for-agent

- [ ] Prozessstart: Datei, stderr-Spiegel, Panic-Hook und Teams-Log sind eingesetzt, bevor ein **Provider** startet. Der Test treibt diese Startfunktion, nicht die Hub-Oberfläche.
- [ ] Prozessstart: ein Fehlschlag von `--check` ist ein **DiagnosticEvent** der Stufe `error`.
- [ ] Prozessstart: ein Fehlschlag von `--mcp` ist ein **DiagnosticEvent** der Stufe `error`.
- [ ] Prozessstart: das MCP-Horcher-Banner bleibt unverändert.
- [ ] Prozessstart: `config.toml`, **Settings** und der **InterfaceLanguage**-Katalog erhalten kein Diagnose-Feld und keine Diagnose-Zeichenkette.
