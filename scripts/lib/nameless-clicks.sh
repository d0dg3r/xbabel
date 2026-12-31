#!/usr/bin/env bash
# Klicks der Oberfläche, die ein Screenreader nicht kennt: `.on_click(` oder ein linker
# `.on_mouse_down(` an einem Element, das nicht über `.spoken(…)` Rolle und Namen hat.
# Ein Klick, der kein eigenes Bedienelement ist, trägt darüber `// no-role: <Grund>`.
# Aufruf: nameless_clicks <repo-root>; gibt je Treffer "pfad:zeile" aus.
# Kontext: docs/specs/screen-readers, scripts/check-agent-guardrails.sh
nameless_clicks() {
  python3 - "$1" <<'PY'
import pathlib, re, sys

root = pathlib.Path(sys.argv[1])
src = root / "crates/xbabel-app/src"
files = sorted(
    p for p in src.rglob("*.rs")
    if re.match(r"(ui_|shell_|main\.rs)", p.relative_to(src).parts[0]) and "tests" not in p.stem
)
# Helfer, deren Ergebnis schon Rolle und Namen trägt.
NAMED = re.compile(r"\.spoken\(|\b(stream_link|action|spoken_row|action_link)\(")
for path in files:
    lines = path.read_text().split("\n")
    for at, line in enumerate(lines):
        # Alles ab dem Testmodul zeichnet nur der Test.
        if line.startswith("#[cfg(test)]") and "mod " in "".join(lines[at + 1:at + 2]):
            break
        hit = re.match(r"(\s*)(.*)\.on_(click|mouse_down)\(", line)
        if not hit or (hit[3] == "mouse_down" and "Middle" in line):
            continue
        indent = len(hit[1])
        chain, up = hit[2], at
        while up > 0:
            up -= 1
            text = lines[up]
            depth = len(text) - len(text.lstrip())
            if not text.strip() or depth > indent:
                continue
            chain += "\n" + text
            if depth < indent and not text.strip().startswith((".", ")", "}")):
                break
        above = "\n".join(lines[max(0, at - 5):at])
        if "// no-role: " not in above and not NAMED.search(chain):
            print(f"{path.relative_to(root)}:{at + 1}")
PY
}
