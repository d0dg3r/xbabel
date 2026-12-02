# 09: In-Call Person Mails, Kalender Companion & Prefilled Event Scheduling

**What to build:** Inside the active **Call** cockpit, users view the active **Participant**'s **Person**-linked **MailMessage** history and matching **UnifiedEvent**s plus free slots, schedule a follow-up prefilled with that **Participant**'s email, and switch **Participant**s in group **Call**s.

**Blocked by:** 08: Modular In-Call Widget Cockpit (Variant B) & Layout Persistence

**Status:** ready-for-agent

- [ ] Hub (`HubController` / Hub UI): `Mails` widget resolves the active **Participant** through `PersonMailIndex`, displays matching **MailMessage**s with expandable body and attachment metadata, and shows the missing-mail-identity notice when no email is known.
- [ ] Hub (`HubController` / Hub UI): `Kalender` widget lists shared/linked **UnifiedEvent**s matching the active **Participant** (email/name), shows upcoming free slots from the user's calendars, and offers **Termin mit Person erstellen** (plus slot pick) opening the event editor prefilled with the **Participant**'s email.
- [ ] Hub (`HubController` / Hub UI): When a **Call** has multiple **Participant**s, `Mails` and `Kalender` display a **Participant** chip selector that switches both widgets cleanly to the selected **Participant**.
- [ ] Headless test at the `HubController` / Hub UI seam covering 1:1 resolution, missing-identity state, event prefill, and multi-participant switching.
