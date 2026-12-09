# 01: Settings area «Transkription» with on/off and an existing model file

**What to build:** A new Settings area «Transkription». It holds the on/off switch (default off), the model choice «Schnell» / «Genau» and «Vorhandene Datei wählen…». A picked file is hash-checked against the known model list and used in place. The status (missing / ready / file missing / wrong hash) comes from the folder and is never stored. Settings search finds every field in both InterfaceLanguages. A new `xbabel-transcribe` crate owns the model list, hashes and the status check.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/controller/settings_catalog.rs`, new `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-store/src/config.rs`, new `crates/xbabel-transcribe/`, `crates/xbabel-app/src/main.rs` (net zero lines)

- [ ] `HubController` test: the area «Transkription» exists, the switch is off by default and its value survives a restart through the config.
- [ ] `HubController` test: picking an existing file with the right hash reports «bereit»; a wrong hash reports «Prüfsumme falsch»; a removed file reports «Datei fehlt» (stand-in hasher).
- [ ] `HubController` test: Settings search finds «Transkription», «Modell» and «Vorhandene Datei wählen…» in DE and EN.
- [ ] `ui_settings/pages.rs` renders the area and calls the controller methods; `main.rs` opens the file chooser portal for «Vorhandene Datei wählen…» without growing.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
