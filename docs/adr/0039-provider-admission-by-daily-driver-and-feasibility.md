# Provider Admission by Daily-Driver Use and Feasibility

xbabel stays a focused **Hub**: calendars, meetings, **Call**s, and chat on one screen, taking the useful slice of each original client rather than cloning it. A new chat or meeting **Provider** is no longer banned by brand (Discord, WhatsApp, Telegram, Signal, iMessage). It is admitted only when people need it several times a day for work or daily life, and when a workable path exists (official API, a first-party client, or a **Session** model like Teams). Missing API, terms of use, or reverse-engineering without a plan can still keep a candidate out. The owner decides admission; a contributor may file the request and build a spike, and merge waits for that yes. This replaces the hard consumer and Discord exclusion in the former ADR-0001. Mail in the **Hub** is the rudimentary client in ADR-0040, not a clone of Gmail or Outlook.

## Considered Options

- **Hard exclusion of consumer messengers and Discord (former ADR-0001):** dropped. The brand ban blocked daily-driver chat that some people actually live in, and it treated every consumer protocol as the same risk.
- **Universal multi-messenger (Beeper/Pidgin style):** still rejected. Shipping every protocol, or merging a **Provider** because the code exists, dilutes the **Hub**.
- **Owner taste with no written test:** rejected. Feature requests would become a mood, and the public README could not say what xbabel is.
- **Calendar-only launcher:** still rejected. Chat and native calling remain daily-driver essentials.

## Consequences

Every proposed **Provider** or feature must pass two tests: it serves the day's scheduling, meetings, telephony, or chat, and it is needed without opening the original client for that daily slice. Depth beyond that slice stays in the original client or becomes a feature request. The public pitch stays **Hub**, never super-app or universal messenger.
