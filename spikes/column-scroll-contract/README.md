# Spike — Column Scroll Contract

**Status:** throwaway HTML — **Variant A chosen**  
**Question:** Welche Spalte scrollt, wenn das Fenster kleiner wird als der Inhalt?

Open:

```bash
xdg-open spikes/column-scroll-contract/index.html
```

URL params: `?variant=A|B|C&height=short|normal|tall&density=many|few&detail=long|short`

Hostet die gewählte Settings-Struktur (Teams Studio Master-Detail aus `spikes/settings-shell`, Variante A) und tauscht nur den **Scroll-Vertrag**.

| Variant | Intent |
|---------|--------|
| **A** | Unabhängige Pane-Scrolls — Master und Detail je eigener Scrollbalken; Area-Nav und Rail scrollen nie |
| **B** | Ein Stage-Scroll — Liste und Detail wachsen mit dem Inhalt; ein Scrollbalken am Settings-Body |
| **C** | Detail-only — nur Detail scrollt; Master ohne Scrollbalken (Suche + Clip); Area-Nav und Rail fix |

Presets erzwingen Overflow: `height=short`, `density=many`, `detail=long`.

**Verdict:** **A — Unabhängige Pane-Scrolls.** Rail / Area-Nav / Stage-Header fix; Master und Detail je eigener Owner. Governing ADR: [ADR-0021](../../docs/adr/0021-column-scroll-contract.md).

B und C bleiben zum Vergleich. Als Nächstes: Spec-Story + `surface`-Seam, dann GPUI (`min_h_0` + `overflow_y_scroll` nur am Owner).
