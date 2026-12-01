# 03: Settings search

**What to build:** One search field sits above the **Settings** areas. It matches area names and field labels in the active **InterfaceLanguage**, without regard to case. An empty query leaves the selected area in place. Several matches appear as a list, and the **Hub** does not open the first hit on its own. Choosing a hit opens that area and shows that field, even when the area was closed. No matches stay visible as an empty result. Switching language matches the new labels.

**Blocked by:** 02: Settings areas

**Status:** ready-for-agent

- [ ] The search field is part of the **Settings** model and matches area names and field labels in the active language.
- [ ] An empty query shows the selected area and no hit list.
- [ ] Several matches are listed, and none is opened until the user chooses one.
- [ ] Choosing a hit selects its area and identifies its field.
- [ ] No matches produce a visible empty result.
- [ ] After a language change, the same query matches the new language's labels.
