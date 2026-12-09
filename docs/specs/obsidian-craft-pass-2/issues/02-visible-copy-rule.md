# 02: Visible-copy rule and guardrail

**What to build:** Visible text never shows a compound glossary identifier (a CamelCase term such as **CalendarSource**, **SpeedDial**, **HubBackup**, **NewsFeed**, **DraftProposal**, **MeetingStage**) or a raw id (a **Provider** account id of the form `provider:kind:n`, an iCal UID). Glossary terms that are plain words (**Person**, **Call**, **Channel**, **Context**) stay allowed. The rule goes into «Visible copy» in `CODING_STANDARDS.md`. `./scripts/check-agent-guardrails.sh` scans string literals returned by the catalog sources for those patterns. Every current hit is seeded into a new allowlist under `scripts/guard-allowlists/` that may only shrink; tickets 03–13 remove their rows, ticket 14 deletes the empty file.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

**Touches:** `CODING_STANDARDS.md`, `scripts/check-agent-guardrails.sh`, a new `scripts/guard-allowlists/` file, a new `scripts/test-guardrail-*.sh`

- [ ] `CODING_STANDARDS.md` «Visible copy» states the rule, with one allowed and one forbidden example.
- [ ] `./scripts/check-agent-guardrails.sh` fails on a catalog string containing a compound glossary identifier that is not in the allowlist.
- [ ] `./scripts/check-agent-guardrails.sh` fails on a catalog string containing a raw `provider:kind:n` id that is not in the allowlist.
- [ ] `./scripts/check-agent-guardrails.sh` fails when the allowlist grows (a row added that the tree does not need).
- [ ] A new `scripts/test-guardrail-*.sh` proves the three failures above on fixtures and passes on the real tree.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
