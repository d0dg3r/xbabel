# Product Scope and Anti-Scope

xbabel is a focused work and daily-life communication hub uniting calendars, meetings/telephony, and primary work chats (Microsoft Teams Org & Personal, Jitsi, Google Meet, SIP/VoIP, Zoom, Slack, Matrix, Nextcloud Talk/BigBlueButton). We explicitly exclude full email clients, consumer messengers (WhatsApp, Telegram, Signal, iMessage), and social/gaming networks (Discord) so the UI and architecture stay sharp and maintainable. Person-centric mail history on a **Person** (not an inbox UI) is a deliberate carve-out documented in ADR-0007.

## Considered Options

- **Universal multi-messenger (Beeper/Pidgin style)**: rejected because supporting every consumer/social protocol dilutes calendar/meeting UX and creates endless bridge/ban maintenance.
- **Calendar-only launcher**: rejected because Microsoft Teams chat and native calling are daily-driver essentials.

## Consequences

Every proposed provider or feature must pass the Hub test: does it serve work/daily scheduling, meetings, telephony, or primary org chats?
