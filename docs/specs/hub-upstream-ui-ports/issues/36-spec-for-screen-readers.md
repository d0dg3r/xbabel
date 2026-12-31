# 36: A spec for screen readers

**What to build:** An own spec for names and roles of lists, buttons, messages and cards, so that a screen reader can read and use the **Hub**. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 31](31-owner-decisions-from-wave-3.md)).

**Blocked by:** None (can start immediately)

**Touches:** `docs/specs/screen-readers/` (new)

**Status:** done

**Upstream:** `802b37bd`, `00e16897`, `750d3147`, `b242113e`, `57a4faf7`

- [x] The spec names what the published UI toolkit can say to a screen reader on Linux, tried in a spike.
- [x] It orders the surfaces: **Conversation** list and stream first, then the **Call Cockpit**, then the rest.
- [x] It names the test seam that shows a control without a name.
- [x] Its tickets are cut and it stands in `docs/specs/README.md` and `docs/FEATURES.md`.

## Comments

- 2026-12-31: Spec, six tickets and the spike `spikes/screen-reader` are in. The published toolkit is enough on Linux (X11 read over AT-SPI). Wayland and Orca are the owner check of the new spec.
