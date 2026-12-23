# 11: Acceptance by hand

**What to build:** The owner proves the **Hub** stays responsive while talking. With a live Teams Org **Account**, `scripts/dev/frame-budget.sh` runs while the owner sends five quick messages and opens five **Conversation**s; a second run does the same with an expired token (the **Session** renews its access while the messages wait). Then the spec closes.

**Blocked by:** 10

**Touches:** `docs/FEATURES.md`, `docs/specs/network-off-the-chat-mutations/spec.md`, `docs/specs/README.md`

**Status:** ready-for-human

- [ ] Run 1: zero gaps over 100 ms outside drawing; all five messages confirmed in order.
- [ ] Run 2 (expired token): zero gaps over 100 ms; the messages show as sending until the renewal, then confirmed.
- [ ] Results recorded under `## Comments` here; spec set to `**Status:** done`, README marker dropped, `docs/FEATURES.md` entry ticked.
