#!/usr/bin/env bash
# Public-README guardrail (docs/specs/public-readme, Ticket 03).
# public_readme_violations <root> prints one line per broken face rule and
# returns 1 when the README lost the pitch, restored a brand ban, dropped
# the contribute block, or promised Windows.
# public_readme_relative_links <root> fails when a relative link in README,
# CONTRIBUTING, or the code of conduct does not resolve.
# Test: scripts/test-guardrail-public-readme.sh

PUBLIC_README_PITCH='xbabel is a native Linux desktop hub. Calendars, meetings, calls, chat, and mail sit on one screen, so you can see your day at a glance. It takes the useful slice of each original client. Everything else stays in that client, or becomes a feature request.'

public_readme_violations() {
  local root="$1"
  local readme="$root/README.md"
  local found=0

  if [[ ! -f "$readme" ]]; then
    echo "README.md is missing"
    return 1
  fi

  if ! grep -F -q -- "$PUBLIC_README_PITCH" "$readme"; then
    echo "README.md lost the locked pitch"
    found=1
  fi

  local brand
  for brand in Discord WhatsApp Telegram Signal iMessage; do
    if grep -F -q -- "$brand" "$readme"; then
      echo "README.md lists $brand (former brand ban)"
      found=1
    fi
  done

  if ! grep -F -q -- 'welcome without a precondition' "$readme"; then
    echo "README.md dropped the contribute invitation"
    found=1
  fi
  if ! grep -F -q -- 'CONTRIBUTING.md' "$readme"; then
    echo "README.md does not link CONTRIBUTING.md"
    found=1
  fi
  if ! grep -F -q -- 'CODE_OF_CONDUCT.md' "$readme"; then
    echo "README.md does not link CODE_OF_CONDUCT.md"
    found=1
  fi

  if grep -E -q -i -- '(^|[^[:alnum:]])Windows([^[:alnum:]]|$)' "$readme"; then
    echo "README.md promises Windows"
    found=1
  fi

  if [[ "$found" -ne 0 ]]; then
    return 1
  fi
  return 0
}

# Every relative Markdown/HTML link in README, CONTRIBUTING, and the code of
# conduct must resolve to a file or directory in the repository.
public_readme_relative_links() {
  local root="$1"
  python3 - "$root" <<'PY'
import re, sys
from pathlib import Path

root = Path(sys.argv[1])
files = ["README.md", "CONTRIBUTING.md", "CODE_OF_CONDUCT.md"]
pat = re.compile(r"!\[[^\]]*\]\(([^)]+)\)|\[[^\]]*\]\(([^)]+)\)|src=\"([^\"]+)\"")
missing = []
for name in files:
    path = root / name
    if not path.is_file():
        missing.append(f"{name} is missing")
        continue
    text = path.read_text(encoding="utf-8")
    for match in pat.finditer(text):
        link = next(g for g in match.groups() if g)
        if link.startswith(("http://", "https://", "mailto:", "#")):
            continue
        target = link.split("#", 1)[0]
        if not target:
            continue
        if not (root / target).exists():
            missing.append(f"{name} -> {target}")
if missing:
    print("Relative link does not resolve:")
    for item in missing:
        print(item)
    sys.exit(1)
PY
}
