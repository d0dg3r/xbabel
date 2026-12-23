# Spike — Public README layouts (throwaway)

PROTOTYPE. Not production. Three structural layouts of the public GitHub README, same agreed copy and screenshots, switchable with `?variant=`.

Question: what should the first public GitHub page look like?

**Verdict (2026-12-22):** **B Story**, with **A**'s social-preview hero instead of the lockup. Chapters stay: glance, useful slice, join. People follows the chapters; Drafts already sits in the slice chapter. The seven pictures remain. A and C stay here for comparison. The real `README.md` waits for a spec.

```bash
xdg-open spikes/readme-public-variants/index.html
```

| Variant | Structure |
| --- | --- |
| **A Poster** | Social preview as the hero, short pitch, cinema-width screenshots stacked |
| **B Story** | Social-preview hero, then three chapters (glance / useful slice / join) |
| **C Sheet** | Sticky left rail for install, platforms, contribute; pictures on the right |

Switch with the gold bar, `←` `→`, or `?variant=A|B|C`. Default is **B**. `?theme=light|dark` mimics GitHub. The monospace block is prototype state, not part of the README.
