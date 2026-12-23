# 10: One character for Chinese and Japanese names

**What to build:** The avatar of a name that starts with a CJK ideograph shows that one character.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/surface/avatar.rs`, `crates/xbabel-app/src/surface/tests/avatar.rs`

**Status:** done

**Upstream:** `ed62562d`

- [x] `surface` monogram: «王小明» gives «王», and «王小明 (David)» gives «王».
- [x] `surface` monogram: characters of the CJK extension planes count too.
- [x] `surface` monogram: names in Latin, Cyrillic, and Hangul letters, phone numbers («#»), and names without letters («?») are unchanged. «David 王» stays «D王».
- [x] Headless test at the seam each checkbox names.
