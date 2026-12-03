# 01: Geheimnisfreie Zeile im Test-Auffang

**What to build:** Ein Entwickler zeichnet ein **DiagnosticEvent** auf und liest genau eine Zeile aus dem Auffang dieses Tests. Die Zeile trägt Zeit in UTC, Stufe, Subsystem (Crate-Name), unsere Meldung und unseren Fehlercode, dazu nur `provider`, `account`, `code` und `host`. `host` ist Host und Port. Ein Zeilenumbruch in der Meldung bleibt in derselben Zeile. Eine fremde Quelle fehlt, Meldung und Code bleiben. Nachricht, Mail, Kalendertext, Token, Cookie und Keyring haben kein Feld, auch auf `debug`. Ein einzelnes Ereignis erzeugt keine Enter-/Exit-Zeile. Ohne `RUST_LOG` gilt `warn`. `RUST_LOG=xbabel_teams=debug` hebt nur dieses Subsystem. Eine globale Stufe gilt für alle. Zwei parallele Tests sehen nur den eigenen Auffang. Der Test schreibt nicht ins echte Datenverzeichnis.

**Blocked by:** None (can start immediately)

**Touches:** Cargo.toml, crates/xbabel-core/Cargo.toml, crates/xbabel-core/src/lib.rs, crates/xbabel-core/src/diagnostics.rs

**Status:** ready-for-agent

- [ ] Diagnostics-Modul: eine aufgezeichnete Zeile trägt UTC-Zeit, Stufe, Subsystem, unsere Meldung und unseren Code.
- [ ] Diagnostics-Modul: ein Zeilenumbruch in der Meldung bleibt auf derselben Zeile.
- [ ] Diagnostics-Modul: `provider`, `account`, `code` und `host` stehen in der Zeile; `host` ist nur Host und Port.
- [ ] Diagnostics-Modul: eine fremde Quelle fehlt, unsere Meldung und unser Code bleiben.
- [ ] Diagnostics-Modul: auf `debug` fehlen Nachricht, Mail, Kalendertext, Token, Cookie und Keyring.
- [ ] Diagnostics-Modul: ein einzelnes Ereignis erzeugt keine Enter-/Exit-Zeile.
- [ ] Diagnostics-Modul: ohne `RUST_LOG` fehlt `info` und `debug`, `warn` ist da.
- [ ] Diagnostics-Modul: `RUST_LOG=xbabel_teams=debug` zeigt `debug` nur für dieses Subsystem.
- [ ] Diagnostics-Modul: ein globales `RUST_LOG=error` blendet `warn` aus.
- [ ] Diagnostics-Modul: ein erwartbarer Eingabefehler auf `info` fehlt bei der Standardstufe; ein unerwarteter Bruch auf `warn` oder `error` ist da.
- [ ] Diagnostics-Modul: zwei überlappende Tests lesen nur den eigenen Auffang und öffnen nicht das echte Datenverzeichnis.
