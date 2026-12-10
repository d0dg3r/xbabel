# 03: No internal traces

**What to build:** Local absolute paths of the owner's machine become repository-relative in the agent rules, the handoff notes and the one Obsidian craft ticket that quotes them. The clone-only scripts and their guardrail test no longer name the owner's internal organisation. The spikes that captured or probed Teams traffic are read once more for embedded responses, identifiers, tenant ids or tokens that belong to real accounts; anything found is replaced by a made-up value or removed. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `.cursor/rules/xbabel.mdc`, `docs/HANDOFF.md`, `docs/specs/obsidian-craft-pass-2/issues/11-personen-form-and-detail.md`, `scripts/lib/teams-engine-clone-only.sh`, `scripts/test-guardrail-clone-only.sh`, `spikes/teams-personal-calling-capture/`, `spikes/teams-personal-call-attach/`, `spikes/teams-personal-avatar-fetch/`

**Status:** ready-for-agent

- [ ] No tracked file contains an absolute path under the owner's home directory.
- [ ] The clone-only scripts no longer name the internal organisation; `scripts/test-guardrail-clone-only.sh` stays green.
- [ ] The three Teams spikes contain no real identifier, tenant id or token. What was checked and changed is noted under `## Comments`, without quoting the real values.
- [ ] `scripts/check-agent-guardrails.sh` stays green.
