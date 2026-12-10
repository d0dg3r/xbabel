# 01: Fixtures carry only made-up people

**What to build:** A guardrail in `scripts/check-agent-guardrails.sh` fails on any e-mail address in a tracked text file, `vendor/` included, whose domain is not `example.com`, `example.org`, `example.net` (or a subdomain), not `users.noreply.github.com`, and not listed in a new allowlist under `scripts/guard-allowlists/`. Then a sweep script applies the replacement list (kept outside the repository, path given as argument) to the tracked files of the current tree, so every real address and name in fixtures, specs and spikes becomes its made-up counterpart: the owner's addresses become `joe@example.com`, the owner's name in fixtures «Jo Example», «Example AG» «Example AG», each third party and the contact MRI in the avatar fixtures their own made-up value. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `scripts/check-agent-guardrails.sh`, `scripts/guard-allowlists/emails.txt` (new), `scripts/test-guardrail-emails.sh` (new), `scripts/dev/public-release/sweep-tree.sh` (new), fixture files under `crates/`, `vendor/teams-engine/crates/`, `docs/specs/` and `spikes/`

**Status:** done

- [x] `scripts/test-guardrail-emails.sh` fails the guardrail for a file with a non-example address, and passes it for an `example.com` address, a `users.noreply.github.com` address and an allowlisted address. Binary files are skipped.
- [x] The sweep script refuses a replacement list path inside the repository, with one clear line.
- [x] After the sweep, `scripts/check-agent-guardrails.sh` is green, the e-mail check included.
- [x] After the sweep, `./scripts/quality-gate.sh` is green: the fixtures changed, not the behaviour.
- [x] The allowlist holds only addresses that must stay, each with a one-line reason.
- [x] No ticket text, comment or commit message quotes a real address from the replacement list.

## Comments

- 2026-12-10 (implementer): Guardrail library, test, allowlist and `sweep-tree.sh` are in; the sweep with the owner's list changed 55 tracked files and leaves no left-hand side of the list in the tree. One address is neither in the list nor an obvious allowlist case: `spikes/hub-premium-ui/index.html` (account label of a Talk account). It stays until the owner decides (add it to the replacement list, or confirm it is made-up). The wiring of the e-mail check into `scripts/check-agent-guardrails.sh` waits for that decision, because it fails on exactly this line.
- 2026-12-10 (implementer): Quality gate green after the sweep. Three expectations followed the swept values by hand: a monogram, and two URL-encoded forms (`%40` in an address, `%20` in a name) that the list only holds in plain form. The history rewrite will meet the same encoded forms in old commits, so the list should also carry them.
- 2026-12-10 (implementer): The owner added a rule for the spike's account domain and the URL-encoded forms of every rule to the list; the re-sweep changed that one spike file, and the e-mail check is now wired into `scripts/check-agent-guardrails.sh`. The three `.lan` addresses moved to `example.com` by hand stay as they were in history: they are test addresses, not people.
