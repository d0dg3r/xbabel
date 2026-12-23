# Skills-Cheat-Sheet

Orientierung, welchen AI-Hero-Skill du als Nächstes rufst. Quelle der Wahrheit bleibt [`.agents/skills/ask-matt/SKILL.md`](../.agents/skills/ask-matt/SKILL.md); diese Seite fasst Situations → Slash-Command und den xbabel-Pfad zusammen.

Skills liegen unter [`.agents/skills/`](../.agents/skills/). Upstream: [aihero.dev/skills](https://www.aihero.dev/skills).

## Wenn …, dann …

| Situation | Skill |
| --- | --- |
| Idee unscharf, Repo offen | `/grill-with-docs` — schreibt [`GLOSSARY.md`](../GLOSSARY.md) und [`docs/adr/`](adr/) |
| Dieselbe Schärfung ohne Repo / ohne Papier | `/grill-me` |
| Frage nur durch Laufen klärbar (Zustand, UI) | `/handoff` raus → `/prototype` unter [`spikes/`](../spikes/) → `/handoff` zurück |
| Zu gross für eine Session, Weg noch nicht sichtbar | `/wayfinder`, danach erst `/to-spec` (nicht direkt bauen) |
| Gespräch ist klar | `/to-spec` → `docs/specs/<slug>/spec.md`, dann `/to-tickets` → `docs/specs/<slug>/issues/` |
| Ein Ticket bauen | `/implement` (treibt `/tdd`); Kontext zwischen Tickets leeren |
| Ganzes Spec in einem Lauf | `/implement-spec` (Tickets nur per `issues/<NN>-*.md`; `Touches:` serialisiert Hot-Files; `eval "$(./scripts/worktree-prep.sh)"` → `target-shared/<branch>`) |
| Kleines Verhalten ohne Spec | `/tdd` allein |
| Diff gegen Spec und Standards | `/code-review`; PR-Text → `/pr` |
| Nach dem Build, vor allem wenn es schiefging | `/retro` (Umgebung, nicht Code) |
| Fremde Bugs / Requests | `/triage` — nicht auf Tickets aus `/to-tickets` |
| Hartnäckiger Bug, Flake, Regression | `/diagnosing-bugs`, danach `/retro` |
| Modul-Form / Seam | `/codebase-design` |
| Aufräumen in ruhiger Minute | `/improve-codebase-architecture` |
| Fachbegriff schärfen / ADR | `/domain-modeling` |
| Antwort steckt in jemand anderem | `/to-questionnaire` |
| Nur ein Mensch kann klicken (Login, Secret, Dashboard) | `/wizard` |
| Lesearbeit an Primärquellen | `/research` |
| Was auf der Upstream-Bibliothek `main` landete | `/upstream-daily-sync` — Inventar und Briefing inkl. Browser, Call-UI und Chat-UI; Cherry-Pick erst nach Ja |
| Letzte Nachricht kam nicht an | `/wait-what` |
| Unsicher | `/ask-matt` |

## Hauptfluss

```mermaid
flowchart TD
  grill["/grill-with-docs"]
  proto{"Prototype nötig?"}
  handoffOut["/handoff → /prototype → /handoff"]
  multi{"Multi-Session?"}
  toSpec["/to-spec"]
  toTickets["/to-tickets"]
  implement["/implement oder /implement-spec"]
  review["/code-review"]
  retro["/retro"]
  triage["/triage"]
  diagnose["/diagnosing-bugs"]
  wayfinder["/wayfinder"]

  grill --> proto
  proto -->|ja| handoffOut --> multi
  proto -->|nein| multi
  multi -->|ja| toSpec --> toTickets --> implement
  multi -->|nein| implement
  implement --> review --> retro

  triage --> implement
  diagnose --> retro
  wayfinder --> toSpec
```

Kette: `/grill-with-docs` → (optional Prototype) → `/to-spec` → `/to-tickets` → `/implement` oder `/implement-spec` → `/code-review` → `/retro`.

In xbabel landen Specs und Tickets unter [`docs/specs/<feature-slug>/`](specs/), nicht unter `.scratch/`. Spikes unter [`spikes/`](../spikes/).

**Kontext:** Schritte bis `/to-tickets` in einem Fenster halten. Jedes `/implement` frisch starten. Smart Zone (~150k Tokens) nicht überziehen — an der Phasengrenze `/compact`, nicht mitten in der Phase.

## Phasengrenze

Erste Ja gewinnt ([PHASE-BOUNDARIES.md](../.agents/skills/ask-matt/PHASE-BOUNDARIES.md)):

1. **Continue** — nächste Phase braucht diese Session als Primärquelle, genug Smart Zone
2. **`/clear`** — Kontext für das Nächste irrelevant
3. **`/handoff`** — neuer Harness, neues Verzeichnis, Kollege, oder Side-Task mitten in der Phase
4. **Subagent** — eng scoped, AFK möglich
5. **`/compact`** — Default am Ende der Liste; an der Grenze, nicht mitten in der Phase

## Nicht dieser Repo

Diese Skills sind installiert, gehören aber nicht in den xbabel-Hauptfluss:

- `/setup-pre-commit`, `/setup-ts-deep-modules`, `/migrate-to-shoehorn`
- `/scaffold-exercises`
- `/writing-fragments` → `/writing-beats` → `/writing-shape`
- `/perfect-docs`, `/software-factory`
- `/teach`, `/loop-me`, `/chief-of-staff`
