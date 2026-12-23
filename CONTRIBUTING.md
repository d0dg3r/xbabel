# Contributing to xbabel

Thanks for your interest. Bold words such as **Hub**, **Provider** or **Conversation** are defined in the [glossary](GLOSSARY.md); please use those words in code, tests and docs.

## Issues and pull requests

- **Issues and feature requests are welcome** without a precondition: bugs, crashes, missing features, unclear docs. Please say which **Provider** and which Linux desktop you use, and attach the relevant lines of the local **DiagnosticEvent** log if you can. Never paste secrets, sign-in data or other people's messages.
- **Small pull requests** (docs, copy, obvious fixes) may land without a prior spec.
- **Larger features** start as an issue. xbabel follows a spec and ticket workflow (below).
- Security problems go through [SECURITY.md](SECURITY.md), not a public issue.
- Please follow the [code of conduct](CODE_OF_CONDUCT.md).

## How work is planned

Every feature starts as a spec, and every spec is cut into tickets:

- `docs/specs/<feature>/spec.md` — the agreed feature spec; the index is [docs/specs/README.md](docs/specs/README.md).
- `docs/specs/<feature>/issues/<NN>-<slug>.md` — vertical slices with a `Status:` line and checkboxes. How tickets move is described in [docs/agents/issue-tracker.md](docs/agents/issue-tracker.md), the triage roles in [docs/agents/triage-labels.md](docs/agents/triage-labels.md).
- Decisions are recorded as ADRs in [docs/adr/](docs/adr/); what is done and what is open is in [docs/FEATURES.md](docs/FEATURES.md).
- Review judgement calls are in [CODING_STANDARDS.md](CODING_STANDARDS.md). Instructions for AI coding agents are in [AGENTS.md](AGENTS.md).

Tickets are built test first: a failing test, then the code that makes it pass. Many design documents are partly in German.

## Crates

The root [Cargo.toml](Cargo.toml) lists these members. `xbabel-app` builds the program; the other crates are libraries.

| Crate | Owns |
| --- | --- |
| [`xbabel-app`](crates/xbabel-app) | The GPUI **Hub**: window, sections, `HubController`, tray, global shortcuts, `--check` startup probe and the `--mcp` server entry point. The `screenshot-fixtures` cargo feature adds fixture **Provider**s for the README pictures and is never in a release build. |
| [`xbabel-core`](crates/xbabel-core) | Domain types, **Provider** traits, Smart-Join link detection, secret and browser boundaries, **DiagnosticEvent** |
| [`xbabel-store`](crates/xbabel-store) | `config.toml`, OS keyring, SQLite cache with full-text search, **Avatar** cache, **NewsFeed** storage |
| [`xbabel-calendar`](crates/xbabel-calendar) | CalDAV, ICS, Google Calendar and Outlook sources, merging into **UnifiedEvent**s |
| [`xbabel-mail`](crates/xbabel-mail) | Address-book and mail sync (Google, Microsoft Graph, CardDAV, IMAP) for **Person**s and **MailMessage**s |
| [`xbabel-teams`](crates/xbabel-teams) | Teams Org and Teams Personal **Session**s, Graph calendar, chat and **Call** **Provider**s on top of the Teams engine |
| [`xbabel-stage`](crates/xbabel-stage) | The Chromium **MeetingStage**, the DevTools protocol, meeting reminders |
| [`xbabel-jitsi`](crates/xbabel-jitsi) | A Jitsi meeting joined natively as a **Call** |
| [`xbabel-sip`](crates/xbabel-sip) | SIP softphone **Call** **Provider** |
| [`xbabel-matrix`](crates/xbabel-matrix) | Matrix chat **Provider** |
| [`xbabel-slack`](crates/xbabel-slack) | Slack chat **Provider** |
| [`xbabel-talk`](crates/xbabel-talk) | Nextcloud Talk chat **Provider** |
| [`xbabel-plugin`](crates/xbabel-plugin) | Host for out-of-process chat plugins over JSON-RPC |
| [`xbabel-babelfish`](crates/xbabel-babelfish) | **Babelfish**: the MCP tools that may only read and create a **DraftProposal**, and the local LLM seam |
| [`xbabel-transcribe`](crates/xbabel-transcribe) | Local speech models for a **Transcript**: model list, file checksums, and whether a model file on disk is complete |
| [`session`](vendor/teams-engine/crates/session) | Teams engine: Teams sign-in and **Session** library (vendored, see [its README](vendor/teams-engine/README.md)) |
| [`chatsvc`](vendor/teams-engine/crates/chatsvc) | Teams engine: Teams chat service library (vendored) |
| [`calling`](vendor/teams-engine/crates/calling) | Teams engine: native **Call** stack with WebRTC media (vendored) |
| [`deep_filter`](vendor/teams-engine/vendor/deep_filter) | DeepFilterNet noise suppression used by `calling` (vendored upstream; listed because it is a path dependency inside the repository) |
| [`xbabel-screenshot-seeder`](tools/screenshot-profile/seeder) | Writes the made-up data for the README pictures through the real store API (see [tools/screenshot-profile/README.md](tools/screenshot-profile/README.md)) |

## Development commands

Build dependencies are the same as in the README's *Build from source* section.

```bash
./scripts/quality-gate.sh                      # rustfmt, tests, clippy -D warnings, --check startup probe
./scripts/cargo-test-one.sh <crate> <test>     # one red/green cycle for a single test
./scripts/check-agent-guardrails.sh            # mechanical checks: glossary words, file size, fixtures, e-mail domains, …
cargo run -p xbabel-app                        # start the Hub from the checkout
cargo run -p xbabel-app -- --check             # startup probe without a window
```

- `quality-gate.sh` must be green before a Rust change is done. CI runs only the guardrails and `quality-gate.sh --fast` (rustfmt and clippy, no tests) on pull requests and `main`; the full gate runs on demand (`gh workflow run quality.yml`) or before a release build (`docs/setup/release.md`).
- `cargo-test-one.sh` builds only the target that holds the test and fails when the filter matches no test.
- At most two xbabel cargo runs share one machine (`XBABEL_CARGO_LANES`, `scripts/lib/cargo-lock.sh`).
- Optional local hooks: `git config core.hooksPath .githooks`.
- The README pictures come from `./scripts/dev/readme-screenshots.sh`; do not edit them by hand.

Test data uses made-up names and `example.com` / `example.org` addresses only; the guardrails reject real e-mail domains.
