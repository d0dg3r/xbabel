# 04: Crafted code marks cannot stall the Hub

**What to build:** A message with very many code marks opens as fast as any other message of its length.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`

**Status:** claimed

**Upstream:** `a0bff188` (parsing part)

The split into words and **CodeBlock**s copies and searches the whole rest of the message again at every mark. The work grows with the square of the length.

- [ ] `xbabel-core`: the work for unclosed `<code>`, unclosed `<pre>`, and lone runs of three backticks grows in proportion to the length. The test counts work or compares two sizes; it holds no fixed time.
- [ ] `xbabel-core`: the result for every existing case is unchanged: fences, HTML code, mixed forms, language names, capital letters in tags, and non-ASCII text around marks.
- [ ] `xbabel-core`: both ways of reading stay apart: messages where HTML counts as code and messages where only fences do.
- [ ] Headless test at the seam each checkbox names.

## Comments

- Every mark is searched once from front to back; the next match, or the answer that none follows, is kept. The test compares 500 with 4000 marks of six kinds and fails above 24 times the work (in proportion: 8, before: about 64).
- Old and new splitter gave the same result for 18.6 million random bodies in both ways of reading (one-off comparison, not in the tree).
