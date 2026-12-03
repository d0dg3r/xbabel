# Spike — Hub Shell Layout Geometry

**Status:** throwaway HTML — **Variant B chosen**  
**Question:** Which shell geometry should the Hub use at narrow / normal / wide so Drafts fills stage height and Calls never stacks directory search over the empty state?

Open:

```bash
xdg-open spikes/hub-shell-layout/index.html
```

URL params: `?variant=A|B|C&width=narrow|normal|wide&scene=drafts|calls|chat`

| Variant | Intent |
|---------|--------|
| **A** | Strict flex-fill — every column/`flex`/`min-width:0`; stage children stretch remaining height |
| **B** | Stage fill + content max-measure (~920px) for dense text; chrome still edge-to-edge |
| **C** | Dense studio — tighter token widths, less padding; still fills height, no overlap |

v1 pick criteria: Drafts height fill + Calls non-overlap. Chat measure is phase-2 preview only.

Governing ADR: [ADR-0020](../../docs/adr/0020-hub-shell-layout-geometry.md).

**Verdict:** **B — Fill + Max-Measure.** Chrome edge-to-edge; Drafts/Calls/Chat content in a readable measure (~920px). Still proves Drafts height fill + Calls non-overlap at all width presets.
