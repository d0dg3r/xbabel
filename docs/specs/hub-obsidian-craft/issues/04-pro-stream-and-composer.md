# 04: Pro-Stream Chat Transcript, CodeBlock Cards, Inline Babelfish Draft, and Account-Safe Composer

**What to build:** Replace left/right chat bubbles in open **Conversation**s and **Channel**s with the left-aligned **Pro-Stream** (centered ~880px reading measure on `#111419`). Group consecutive messages from the same sender (collapsing repeated headers and showing hover timestamps), mark the user's own messages with a 2px Champagne Gold left accent bar and subtle warm tint (`rgba(212,168,75,0.045)`), render **CodeBlock** cards on `#0D1015` with `#191E27` header, `JetBrains Mono`, language label, and copy button, show an inline **Babelfish** **DraftProposal** banner above the composer when a draft exists for the active **Conversation** (`In Composer` / `Verwerfen`), and upgrade the composer (`#191E27`) with a persistent *"Antworten als `<Account> · <Provider>`"* identity strip and the single filled Champagne Gold `Senden` button.

**Blocked by:** 01, 03

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/ui_calendar.rs`

- [ ] `surface.rs` defines the Pro-Stream layout and paint roles (left-aligned stream, own-message 2px Champagne accent bar + subtle wash, grouped-message gutter, `JetBrains Mono` **CodeBlock** card roles, elevated composer border/focus ring).
- [ ] `HubController` computes message grouping for consecutive messages from the same author within a **Conversation** or **Channel**.
- [ ] `HubController` exposes the explicit composer identity label (*"Antworten als `<Account> · <Provider>`"*) for the active **Conversation** so the user always sees which **Account** will send.
- [ ] `HubController` surfaces any matching pending **DraftProposal** inline for the active **Conversation**, supporting apply-into-composer (without auto-sending) and dismiss.
- [ ] `render_chats` center pane renders the Pro-Stream, **CodeBlock** cards with copy feedback, inline **Babelfish** draft banner, and upgraded composer.
- [ ] `surface` and `HubController` seam tests pass and `./scripts/quality-gate.sh` is green.
