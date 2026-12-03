# 02: Shell verdrahten — Fill + Min-Fenster

**What to build:** The **Hub** window opens with the geometry minimum size, keeps the labeled rail, and draws rail / optional inspector / workspace stage widths from `surface` tokens. The stage claims remaining width and height under the titlebar (flex-fill / min-width-zero), so maximising grows the working area instead of leaving dead chrome. No icon-collapsed rail and no draggable splitters.

**Blocked by:** 01 · Geometry-Vertrag auf surface

**Status:** ready-for-agent

- [ ] Hub shell rail and titlebar brand column widths come from the `surface` rail token (aligned with each other).
- [ ] Hub calendar inspector width comes from the `surface` inspector token when the inspector is visible.
- [ ] Hub workspace stage fills remaining width and height beside rail/inspector and under the titlebar.
- [ ] Hub window open path applies the `surface` minimum window size.
- [ ] Headless tests at the `surface` seam still own the token and min-size contract; shell wiring consumes them and is not a second geometry seam.
