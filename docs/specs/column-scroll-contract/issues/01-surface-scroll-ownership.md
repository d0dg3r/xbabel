# 01: Scroll-Owner-Policy auf surface

**What to build:** The Hub `surface` module exposes Variant A scroll ownership: chrome roles that **never** scroll (rail, titlebar, **Settings** area navigation, stage headers) and content panes that **own** vertical overflow (`OwnScrollbar`) for **Settings** master, **Settings** detail, Drafts list, Drafts preview, and Calls side / companion as applicable. Stage-unity scroll and master-clip-without-scrollbar are not the product default. Agents and shell code can read one contract. No GPUI wiring required in this ticket — the contract is verifiable by headless tests alone.

**Blocked by:** None (can start immediately)

**Touches:** crates/xbabel-app/src/surface.rs

**Status:** ready-for-agent

- [ ] `surface` marks rail, titlebar, **Settings** area navigation, and stage headers as **Never** (no vertical scrollbar owner).
- [ ] `surface` marks **Settings** master and **Settings** detail as **OwnScrollbar**.
- [ ] `surface` marks Drafts list and Drafts preview as **OwnScrollbar**, and names Calls side / companion with the same ownership vocabulary where it is a multi-column content pane.
- [ ] `surface` does not expose stage-unity scroll or master-clip-without-scrollbar as the product default for those panes.
- [ ] Headless tests at the `surface` seam cover the policies above; the shell is not a second automated seam.

```css
/* Decision-rich trim from spikes/column-scroll-contract Variant A */
.area-nav { overflow: hidden; }
.master-body { overflow-y: auto; }
.detail { overflow-y: auto; }
.split { overflow: hidden; min-height: 0; }
```
