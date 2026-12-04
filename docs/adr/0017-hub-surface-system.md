# The Hub Keeps Its Own Surface System

The native **Hub** should feel as finished as current Teams, without becoming Teams. It keeps its **Context** filter and sections, and draws them from one shared surface system. The rail is icons ([ADR-0023](0023-icon-rail.md)), not a labeled list. Teams is the finish bar, not the layout.

## Considered Options

- **Clone the Teams shell** (Fluent purple, drop the **Context** filter and the section model): rejected. The **Hub** already has a structure worth keeping. The narrow icon rail alone is [ADR-0023](0023-icon-rail.md).
- **Restyle one section first** (Calendar, Chats, or Settings): rejected. Those interiors inherit a shared shell. Redesigning them before the shell exists would paint the same hex values a second time.
- **Leave GPUI for a web shell** so the chrome can be CSS: rejected. [ADR-0002](0002-rust-gpui-greenfield-and-linux-first.md) already chose GPUI. Inter ships with the app under the SIL Open Font License. The **Hub** does not depend on Inter being installed on the machine.
- **Keep teal as a second brand color** next to gold: rejected for chrome. Gold stays the only brand accent on the existing navy surfaces. Warning and error stay status colors. A calendar's chosen source color stays a source color.

## Consequences

- The **MeetingStage** stays the provider's own page. This decision does not restyle it.
- Dark mode stays.
- Type is Inter. Title is Semibold, body is Regular, meta is Regular, smaller, and muted. The shell is denser than today's pill rail, and still readable.
- Rail, filter, and tabs use a quiet gold tint. An inactive item is text on the navy surface, not its own card. A page has at most one filled gold button, and that button is the primary action.
- This pass is done when the rail, the page header, cards, buttons, and type all use that system. The calendar grid, the chat thread, and the settings forms are a later pass.
