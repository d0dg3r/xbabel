# Dateiform

Eine Rust-Datei unter `crates/` hat einen Grund, sie zu öffnen. Der Dateiname ist dieser Grund. `vendor/` gilt hier nicht.

Zeilenzahl ist `wc -l`, Produktion und Tests zusammen. Die Decke ist **1200**. Darüber ist die Datei eingefroren.

## Eingefrorene Datei

Die Liste steht in [`scripts/guard-allowlists/rust-file-ceilings.txt`](../../scripts/guard-allowlists/rust-file-ceilings.txt). Jede Zeile ist `pfad wc-l` und muss exakt stimmen. `./scripts/check-agent-guardrails.sh` fällt durch, wenn:

- eine Datei unter `crates/` über 1200 Zeilen hat und nicht in der Liste steht
- eine gelistete Datei nicht mehr exakt diese Zeilenzahl hat
- eine Zahl gegenüber `HEAD` steigt
- eine gelistete Datei auf 1200 oder darunter fällt und die Zeile noch da ist
- eine Zeile auf eine Datei zeigt, die es nicht mehr gibt

Schrumpft die Datei, setzt derselbe Change die Zahl auf das neue `wc -l`. Fällt sie auf 1200 oder darunter, fliegt die Zeile raus. Die Zahl anzuheben ist kein Ausweg.

Ein Fix in einer eingefrorenen Datei verschiebt mindestens so viele Zeilen, wie er hinzufügt. Üblich ist: das Verhalten, das du anfasst, zieht in das Geschwister aus [`code-matrix.md`](code-matrix.md), die Tests dazu gleich mit. Die öffentliche Oberfläche bleibt. Methoden von `HubController`, `XbabelHubView` und den Provider-Traits behalten ihren Namen.

`crates/xbabel-core/src/domain.rs` ist der Typenkatalog und bleibt eine Datei, auch über 1200. Neue Domain-Typen landen dort.

## Wohin neues Verhalten kommt

1. In [`code-matrix.md`](code-matrix.md) die Zeile mit diesem Verhalten öffnen.
2. Liegt die Datei unter 1200, kommt das Verhalten dorthin. Liegt sie bei 900 oder mehr, zuerst `wc -l` messen. Der Change, der 1200 reissen würde, öffnet das Geschwister, bevor er anhängt.
3. Ist die Datei eingefroren, kommt das Verhalten in das benannte Geschwister. Das Geschwister ist ein Kindmodul (`controller/chats/chat_list.rs`, nicht eine neue öffentliche Schicht). `impl HubController` bleibt `impl HubController`.
4. `pub(super)` nur für einen Helfer, den ein Geschwister schon aufruft. Ein Helfer mit einem Aufrufer bleibt privat in seiner Datei.
5. Ein neues Trait, ein neuer öffentlicher Typ oder ein umbenannter Methodenname ist eine Verhaltensänderung, kein Dateischnitt.

## Tests

Ein Test sperrt ein Verhalten und lebt im Modul, das dieses Verhalten enthält, oder in einem Kind davon. So sieht er private Hilfen. Ein Testmodul, das selbst 1000 Zeilen überschreitet, teilt sich nach demselben Grund, bleibt aber Kind dieses Moduls.

Tests unter `crates/<crate>/tests/` zählen mit. Eine neue Testdatei über 1200 Zeilen ist kein Ort für das nächste Verhalten. Der nächste Test kommt in eine neue Datei mit dem engeren Namen.

## Shell-Literale

`.child("…")` in der Shell ist Katalogtext. Der Guardrail gilt für Dateien, die `ui_*.rs` heissen. Zieht UI in einen Ordner `ui_*/**/*.rs`, erweitert derselbe Change den Glob in `scripts/check-agent-guardrails.sh`. Sonst gilt das Verbot dort nicht mehr.

## Was liegen bleibt

Unter der Decke bleibt eine Datei ganz, solange sie einen Grund hat. Ein Schnitt ohne schon vorhandenen zweiten Grund (Liste, Senden, Termin) wartet. `domain.rs` bleibt der eine Typenkatalog.
