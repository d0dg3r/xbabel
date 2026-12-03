# 01: Geometry-Vertrag auf surface

**What to build:** The Hub `surface` module exposes Variant B shell geometry: named tokens for rail, inspector, Drafts list, Calls side, content max-measure (~920), and shared pad/gap as needed; a fill-vs-measure policy that marks shell / Drafts / Calls idle as **fill** and chat-like reading as **max-measure**; and a hard minimum window size constant (~1024×640 class). Agents and shell code can read one contract instead of inventing `px(...)` stacks. No GPUI wiring required in this ticket — the contract is verifiable by headless tests alone.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `surface` exposes rail, inspector, Drafts-list, Calls-side, and content max-measure tokens in the Variant B band (spike: 220 / 300 / 300 / 340 / ~920).
- [ ] `surface` marks Drafts and Calls idle as **fill**, and chat-like reading as **max-measure**.
- [ ] `surface` exposes a minimum window size constant suitable for the narrow v1 proof (no icon-rail collapse).
- [ ] Headless tests at the `surface` seam cover the tokens and policies above; the shell is not a second automated seam.

```css
/* Decision-rich trim from spikes/hub-shell-layout Variant B */
--rail-w: 220px;
--inspector-w: 300px;
--drafts-list-w: 300px;
--calls-side-w: 340px;
--measure: min(920px, 100%);
```
