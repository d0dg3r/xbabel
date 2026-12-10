# 14: Close-out — empty allowlist and screen evidence

**What to build:** The visible-copy allowlist from ticket 02 is empty and deleted, so the guardrail now holds with no exceptions. A screen-by-screen screenshot run over every main screen and state of the audit (**Today**, Calendar day / week / month / agenda / inspector / editor, Chats / Groups / **Channels** list and open, new-chat card, **Personen** list, form, hint and detail, **Calls**, **Drafts**, every **Settings** area, command palette) serves as evidence for the PR; the screenshots stay outside the repository. The spec closes per the issue tracker's Spec Done rule.

**Blocked by:** 01, 02, 03, 04, 05, 06, 07, 08, 09, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26

**Status:** done

**Touches:** `scripts/guard-allowlists/` (delete the visible-copy file), `scripts/check-agent-guardrails.sh`, `docs/specs/obsidian-craft-pass-2/spec.md`, `docs/specs/README.md`, `docs/FEATURES.md`

- [x] The visible-copy allowlist is deleted and `./scripts/check-agent-guardrails.sh` passes with no exception list.
- [x] The screenshot run covers every screen and state listed above, in German and English, and no screen shows a compound glossary identifier, a raw id, or a sentence in the wrong **InterfaceLanguage**.
- [x] `docs/specs/obsidian-craft-pass-2/spec.md` is `**Status:** done`, its `docs/specs/README.md` row drops `ready-for-agent`, and `docs/FEATURES.md` marks Obsidian Craft Pass 2 done.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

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
- Second close-out run (2026-12-10, after 20–24): screenshots in `xbabel-worktrees/screenshot-profile/screenshots/14b/{de,en}/` (outside the repository), states opened through `XBABEL_SCREEN` and `XBABEL_LAUNCH`; palette, editor and inspectors through the palette by keyboard. The Personen hint was shot with both `address_book_sources` set to `enabled = false` in the profile's `config.toml`, then `./reseed.sh`. Fixed test-first in `0999d18fc` (German **Hub**): the Personen hint («Einstellungen → Konten»), «+ Konto oder Dienst verbinden», «Verbundene Chat-Konten», «Nur lesen», «Niedrig (WebRTC NS)» / «Aus (Musikmodus)» / «Musikmodus», «Pro Konto», «Ohne GPU-Unterstützung gebaut». Gone since the first run: raw **Account** ids (calendar source rows show the **Account** name), raw sync errors on the **Account** card, the cut-off palette key hint, and «Bereits geladene Chats» on **Channels**. No «Teams-Session gestoppt.» notice appeared on the English **Hub** (that notice only shows after a stop click).
- Screenshot box stays open. Still visible, too large for this ticket:
  - Calendar **Month** view: the grid's day cells are not stretched to their rows (`render_month_grid` in `ui_calendar/grids.rs`, a row `h_flex` without stretch), so the cells float centred at different heights with large empty bands, and there is no weekday header. Both languages.
  - **Settings** → Konten, Teams-Sessions row: the action buttons overflow the card on the right («Ohne F…» / «No window» cut off).
  - New-chat card: rows of **Person**s without a chat route («David Probst», «Greta Muster», «Hanna Demo») are drawn smaller and less indented than the other rows.
  - Calendar Day view: the 90-minute card «Planung Q1» clips its time line at the bottom; the view has no hour labels.
- Not shot: the English inspector with an editable **UnifiedEvent**. Keyboard automation stopped because focusing the jailed window while the user was typing let the user's keystrokes reach the jailed palette («tPlanungest ist f»); that PNG was deleted. Re-shoot it and the four German screens fixed in `0999d18fc` (personen-hint, settings-accounts, settings-devices, settings-transcription) when the desktop is idle. Not coverable from the seed: an open message stream, directory hits, an active **Call** or meeting window.
- Orchestrator (2026-12-10, after the second run): the Teams-Sessions overflow and the uneven new-chat card rows are now tickets 25 and 26. The month view (cells of uneven height, no weekday header) and the day view (no hour labels, clipped time line) are grid geometry, which the spec's Out of Scope gives to the future «Kalender-Raster» spec; they do not block this ticket. Re-shoots after 25/26: the English inspector, the German personen-hint, settings-accounts, settings-devices and settings-transcription, plus the screens 25/26 change, taken only when the user says the desktop is free (focus incident of the second run).
- Orchestrator (2026-12-10, close): re-shoots taken on an idle desktop at the integration tip `31eb26ed4` (tickets 25 and 26 merged): German Geräte, Transkription, Personen hint, Konten and new-chat card; English inspector, Accounts and new-chat card. 31 states per language now sit in `xbabel-worktrees/screenshot-profile/screenshots/14b/{de,en}/` (outside the repository). No compound glossary identifier, raw id or wrong-language sentence remains. Not coverable from the seed: an open message stream, directory hits, an active **Call** or meeting window. Month and day grid geometry stays with the future «Kalender-Raster» spec. Review notes: the new-chat placeholder is cut off («An: Person, Name oder E-»), and English says «Check Session» with a capital S.
