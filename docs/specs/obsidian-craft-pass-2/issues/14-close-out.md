# 14: Close-out — empty allowlist and screen evidence

**What to build:** The visible-copy allowlist from ticket 02 is empty and deleted, so the guardrail now holds with no exceptions. A screen-by-screen screenshot run over every main screen and state of the audit (**Today**, Calendar day / week / month / agenda / inspector / editor, Chats / Groups / **Channels** list and open, new-chat card, **Personen** list, form, hint and detail, **Calls**, **Drafts**, every **Settings** area, command palette) serves as evidence for the PR; the screenshots stay outside the repository. The spec closes per the issue tracker's Spec Done rule.

**Blocked by:** 01, 02, 03, 04, 05, 06, 07, 08, 09, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24

**Status:** ready-for-agent

**Touches:** `scripts/guard-allowlists/` (delete the visible-copy file), `scripts/check-agent-guardrails.sh`, `docs/specs/obsidian-craft-pass-2/spec.md`, `docs/specs/README.md`, `docs/FEATURES.md`

- [x] The visible-copy allowlist is deleted and `./scripts/check-agent-guardrails.sh` passes with no exception list.
- [ ] The screenshot run covers every screen and state listed above, in German and English, and no screen shows a compound glossary identifier, a raw id, or a sentence in the wrong **InterfaceLanguage**.
- [ ] `docs/specs/obsidian-craft-pass-2/spec.md` is `**Status:** done`, its `docs/specs/README.md` row drops `ready-for-agent`, and `docs/FEATURES.md` marks Obsidian Craft Pass 2 done.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Review sweep (screenshot run after tickets 01–11): blockers for «no screen shows … a sentence in the wrong **InterfaceLanguage**». The review fix does not fix them:
  - Raw **Provider** / webview status errors (`shown_status_error`) in red above Chats, Groups, **Channels** and **Calls**: owned by ticket 15.
  - «Calls & Meetings» for both languages (`calls_heading`): owned by ticket 16.
  - **Today** unread card: a nameless **Group** shows a blank title (spec story 16): owned by ticket 17.
  - Rail unread count and list-header unread count disagree: owned by ticket 18.
  - Command palette: the German title runs into the key hint. No ticket owns this yet.
- Close-out run (2026-12-10): the allowlist is gone; every former row now reads in plain words in both languages, each behind a Hub test that went red first. Screenshots of 15 screens per language sit in `xbabel-worktrees/screenshot-profile/screenshots/14/{de,en}/` (outside the repository). Fixed test-first during the run: the rail month title (German Hub drew «December 2026»), the account banner (raw «no fresh token for …» on a German Hub), and «Hinweis: Org-Conversation-Verlauf fehlt».
- Screenshot box stays open. Still visible, too large for this ticket:
  - Raw account ids (`seed-teams-work`, in real use `teams:org:n`) on the Settings account card, the detail subtitle and the Teams-Sessions row. Source: fallback `account_id.0.clone()` in the frozen `settings_accounts.rs`.
  - Raw browser error on the Teams Org account card («browser protocol error: page script failed: SecurityError …»), English on a German Hub. No catalog sentence for it yet.
  - German Settings still says «Accounts»; the Teams-Sessions row says «Stop» beside «Stoppen» above it.
  - Command palette: the German key hint is cut off («Esc schli…»); no ticket owns this.
  - The Channels status line speaks of «Bereits geladene Chats».
- Not covered by the seed in the network-less jail: an open message stream (a palette open shows the missing-history notice instead), directory hits, an active **Call** or meeting window. Mouse automation does not work on this desktop, so Day / Month / Agenda views, the new-chat card, the Personen form and hint, the Drafts preview and the other **Settings** areas were not reached; they need a manual pass.
- Orchestrator (2026-12-10): the open screen defects above are now tickets 20 (raw account id), 21 (account card error sentence, Channels wording), 22 (Settings in one language) and 23 (palette key hint fits). The unreached states get ticket 24 (`XBABEL_SCREEN` named screen states). Spec Done from this ticket's close-out run is withdrawn until 20–24 are merged; the allowlist removal stays. The re-run of this ticket shoots every listed state in both languages through `XBABEL_SCREEN`, then closes the spec again.
