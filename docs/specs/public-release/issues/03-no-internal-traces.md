# 03: No internal traces

**What to build:** Local absolute paths of the owner's machine become repository-relative in the agent rules, the handoff notes and the one Obsidian craft ticket that quotes them. The clone-only scripts and their guardrail test no longer name the owner's internal organisation. The spikes that captured or probed Teams traffic are read once more for embedded responses, identifiers, tenant ids or tokens that belong to real accounts; anything found is replaced by a made-up value or removed. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `.cursor/rules/xbabel.mdc`, `docs/HANDOFF.md`, `docs/specs/obsidian-craft-pass-2/issues/11-personen-form-and-detail.md`, `scripts/lib/teams-engine-clone-only.sh`, `scripts/test-guardrail-clone-only.sh`, `spikes/teams-personal-calling-capture/`, `spikes/teams-personal-call-attach/`, `spikes/teams-personal-avatar-fetch/`

**Status:** done

- [x] No tracked file contains an absolute path under the owner's home directory.
- [x] The clone-only scripts no longer name the internal organisation; `scripts/test-guardrail-clone-only.sh` stays green.
- [x] The three Teams spikes contain no real identifier, tenant id or token. What was checked and changed is noted under `## Comments`, without quoting the real values.
- [x] `scripts/check-agent-guardrails.sh` stays green.

## Comments

- Paths: `.cursor/rules/xbabel.mdc` and `docs/HANDOFF.md` now say «this repository»; the craft ticket 11 names its screenshots as `../xbabel-worktrees/…` relative to the repository root. `git grep` finds no path under the owner's home directory; the remaining `/home/…` and `/Users/…` hits are made-up test paths or upstream WebRTC comments in `vendor/`.
- Clone-only: `scripts/lib/teams-engine-clone-only.sh` now flags any owner-qualified Teams engine path or URL (PCRE, `vendor/teams-engine` excluded) instead of one organisation name. `scripts/test-guardrail-clone-only.sh` uses a made-up organisation and also checks that the in-tree `vendor/teams-engine/` path does not count (red before the lib change, green after).
- Spikes: all tracked files of `teams-personal-calling-capture`, `teams-personal-call-attach` and `teams-personal-avatar-fetch` read in full, plus every added line in their history scanned for MRIs, GUIDs/tenant ids, JWT-shaped tokens, thread ids, CIDs and e-mail addresses. The tree holds only placeholder MRIs (`8:live:example`), made-up addresses already set by ticket 01, hosts, paths and key names; no response bodies, tenant ids or token values. History holds e-mail addresses that the replacement list already covers. Nothing changed in the spikes.
- Not in this ticket's `Touches`: the organisation name still appears in Rust tests (`crates/xbabel-teams/tests/teams_engine_vendor_tree.rs`, Slack team-name fixtures in `crates/xbabel-app/src/controller/…`) and in `docs/setup/release.md` (Forgejo repository path).
- 2026-12-10, follow-up: the organisation name is gone from every tracked file. Slack team-name fixtures in `crates/xbabel-app/src/controller/` now use `example-team`; the unfinished-domain probe in `crates/xbabel-teams/tests/directory_person.rs` uses `joe@example.n`; `crates/xbabel-teams/tests/teams_engine_vendor_tree.rs` flags any owner-qualified Teams engine path or URL, as the in-tree vendor copy is the only allowed one, matching `scripts/lib/teams-engine-clone-only.sh`; `docs/setup/release.md` names the Forgejo repository as `<forgejo>/<owner>/xbabel` for the owner to fill in. `git grep -i` for the name finds nothing.
