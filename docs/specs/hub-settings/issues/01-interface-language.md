# 01: InterfaceLanguage

**What to build:** The **Hub** has one **InterfaceLanguage**, German or English, and shows only that language. On first launch, a system language code that starts with `de` (`de`, `de-CH`, `de-DE`, `de-AT`) selects German. Every other code selects English. A choice saved in the Hub configuration wins over the system on the next launch. Changing the language applies immediately, without a restart. German uses Swiss spelling. Product names stay unchanged. The rail and the language control are drawn from that catalog. Old configuration without a saved choice still loads and follows the system rule.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] A system code starting with `de` resolves to German when nothing is saved.
- [ ] Any other system code resolves to English when nothing is saved.
- [ ] A saved choice overrides the system code on the next resolve.
- [ ] Changing the choice updates the visible catalog immediately.
- [ ] Rail strings and the language control exist in both languages, and the German ones use Swiss spelling.
- [ ] Configuration written before this field existed still loads.
