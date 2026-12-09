#!/usr/bin/env python3
"""Verdict for scripts/dev/frame-budget.sh: frame times per HubSection and the worst frames.

Usage: frame_budget.py <log> [budget-ms] [stall-ms]
Reads `xbabel-frame-probe t_us=… section=…` (printed at the start of each render, frame_probe.rs)
and the `frame duration: …` line GPUI prints after drawing that frame (ZED_MEASUREMENTS).
draw     = GPUI's frame duration: render, layout and paint.
interval = time from this frame's start to the next frame's start. With the probe asking for a
           frame every frame, interval - draw is UI-thread work outside drawing (event handling,
           sync results) plus the wait for the next vsync.
Exit 0 = draw p95 within budget and no stall, 1 = over budget or a stall, 2 = no frames.
"""
import re
import sys

PROBE = re.compile(r"xbabel-frame-probe t_us=(\d+) section=(\w+)")
DRAW = re.compile(r"frame duration: ([\d.]+)(ns|µs|us|ms|s)\b")
UNIT_MS = {"ns": 1e-6, "µs": 1e-3, "us": 1e-3, "ms": 1.0, "s": 1000.0}
WARMUP_US = 2_000_000


def pct(values, p):
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, int(len(ordered) * p))]


def frames(path):
    out, pending = [], None
    with open(path, errors="replace") as handle:
        for line in handle:
            probe = PROBE.search(line)
            if probe:
                pending = [int(probe.group(1)), probe.group(2), None]
                out.append(pending)
                continue
            draw = DRAW.search(line)
            if draw and pending is not None and pending[2] is None:
                pending[2] = float(draw.group(1)) * UNIT_MS[draw.group(2)]
    for this, after in zip(out, out[1:]):
        this.append((after[0] - this[0]) / 1000.0)
    return [f for f in out if f[2] is not None and len(f) == 4 and f[0] >= WARMUP_US]


def main():
    log = sys.argv[1]
    budget = float(sys.argv[2]) if len(sys.argv) > 2 else 16.0
    stall = float(sys.argv[3]) if len(sys.argv) > 3 else 100.0
    rows = frames(log)
    if not rows:
        print("frame-budget: no frames (did the app start? is XBABEL_FRAME_PROBE wired?)")
        return 2
    print(f"{'section':<10} {'frames':>6} {'draw p50':>9} {'draw p95':>9} {'draw max':>9} "
          f"{'gap p95':>8} {'gap max':>8}")
    sections = []
    for t_us, section, draw, interval in rows:
        if section not in sections:
            sections.append(section)
    for section in sections:
        mine = [r for r in rows if r[1] == section]
        draws = [r[2] for r in mine]
        gaps = [max(0.0, r[3] - r[2]) for r in mine]
        print(f"{section:<10} {len(mine):>6} {pct(draws, .5):>8.1f}  {pct(draws, .95):>8.1f}  "
              f"{max(draws):>8.1f}  {pct(gaps, .95):>7.1f}  {max(gaps):>7.1f}")
    draws = [r[2] for r in rows]
    gaps = [max(0.0, r[3] - r[2]) for r in rows]
    print(f"{'all':<10} {len(rows):>6} {pct(draws, .5):>8.1f}  {pct(draws, .95):>8.1f}  "
          f"{max(draws):>8.1f}  {pct(gaps, .95):>7.1f}  {max(gaps):>7.1f}")
    print("\nworst frames (t s, section, draw ms, gap ms):")
    for t_us, section, draw, interval in sorted(rows, key=lambda r: -r[3])[:10]:
        print(f"  {t_us / 1e6:7.2f}  {section:<10} {draw:7.1f}  {max(0.0, interval - draw):7.1f}")
    p95 = pct(draws, .95)
    stalls = sum(1 for gap in gaps if gap > stall)
    verdict = "GREEN" if p95 <= budget and stalls == 0 else "RED"
    print(f"\n{verdict}: draw p95 {p95:.1f} ms (budget {budget:.0f} ms), "
          f"{stalls} stalls over {stall:.0f} ms outside drawing")
    return 0 if verdict == "GREEN" else 1


if __name__ == "__main__":
    sys.exit(main())
