#!/usr/bin/env python3
"""Verdict for scripts/dev/teams-list-parity.sh: does the Hub list match the Teams web client?

Usage: teams_list_parity.py <work-dir>
Reads raw_org.jsonl, org_favorites.txt, raw_personal.jsonl, web_org_ids.txt, hub_org_ids.txt, hub_personal_ids.txt.

Org: models what the Hub displays (cache rows minus Teams-hidden rows minus the
ADR-0033 window) and diffs it against the chat ids the web client renders.
The model mirrors conversation_row_is_hidden (org_message_io.rs),
conversation_in_web_window (chat_list.rs) and the Org pinned flag
(`properties.favorite` or the CSA Favorites folder, org_listing.rs);
change it when they change.
Personal: the web tree is not readable yet, so it checks the cache against the
CSA rows (empty or stale rows must be gone; mirrors empty_conversation). A
`hidden: true` row stays: Teams web lists it, read or not (conversation-list-web-parity 08),
so a hidden chat row the Hub cache lacks is red.
Exit 0 = green, 1 = red.
"""
import json
import sys
from datetime import datetime

WINDOW_MS = 183 * 86_400 * 1000
work = sys.argv[1]


def ids(name):
    with open(f"{work}/{name}") as handle:
        return [line.strip() for line in handle if line.strip()]


def rows(name):
    with open(f"{work}/{name}") as handle:
        return {row["id"]: row for row in map(json.loads, handle)}


def epoch_ms(stamp):
    if not stamp:
        return None
    stamp = stamp.strip()
    if stamp.endswith("Z"):
        stamp = stamp[:-1] + "+00:00"
    if "." in stamp:
        base, rest = stamp.split(".", 1)
        offset_pos = max(rest.rfind("+"), rest.rfind("-"))
        frac, offset = (rest[:offset_pos], rest[offset_pos:]) if offset_pos != -1 else (rest, "")
        frac = (frac + "000000")[:6]
        stamp = f"{base}.{frac}{offset}"
    return int(datetime.fromisoformat(stamp).timestamp() * 1000)


def last_activity(row):
    return epoch_ms((row.get("lastMessage") or {}).get("originalarrivaltime"))


def org_hidden(row):
    props, thread = row.get("properties") or {}, row.get("threadProperties") or {}
    if row.get("isHidden") is True or "true" in (str(props.get("hidden")).lower(), str(thread.get("hidden")).lower()):
        return True
    if str(props.get("isemptyconversation")).lower() == "true":
        return True
    marks = [int(props[k]) for k in ("unpinnedTime", "historyHiddenTime", "clearHistoryTime")
             if str(props.get(k) or "").isdigit() and int(props[k]) > 0]
    last = last_activity(row)
    return bool(marks) and (last is None or last <= max(marks))


def is_chat(row):
    return (row.get("threadProperties") or {}).get("threadType") != "space"


def org_pinned(row):
    return (row.get("properties") or {}).get("favorite") == "true" or row["id"] in favorites


red = False
org, web, hub_org = rows("raw_org.jsonl"), set(ids("web_org_ids.txt")), ids("hub_org_ids.txt")
favorites = set(ids("org_favorites.txt"))
listed = [org[i] for i in hub_org if i in org and not org_hidden(org[i])]
newest = max((a for a in map(last_activity, listed) if a), default=None)
shown = {r["id"] for r in listed
         if org_pinned(r)
         or last_activity(r) is None or newest is None or last_activity(r) >= newest - WINDOW_MS}
web_chats = {i for i in web if i in org and is_chat(org[i])}
extra, missing = sorted(shown - web), sorted(web_chats - shown)
print(f"org: hub cache {len(hub_org)} | hub display {len(shown)} | web chats {len(web_chats)}"
      f" | favorites folder {len(favorites)}"
      f" | web ids chatsvc does not list {len(web - set(org))}")
for label, group in (("shown by the hub, not by web", extra), ("shown by web, not by the hub", missing)):
    for conversation_id in group:
        row = org[conversation_id]
        kind = (row.get("threadProperties") or {}).get("productThreadType") or "?"
        last = ((row.get("lastMessage") or {}).get("originalarrivaltime") or "")[:10]
        print(f"  {label}: {kind} last={last or '-'} {conversation_id[:24]}…")
red |= bool(extra or missing)

personal, hub_personal = rows("raw_personal.jsonl"), ids("hub_personal_ids.txt")
stale = [i for i in hub_personal if i not in personal]


def personal_empty(row):
    """Mirrors empty_conversation (personal_message.rs); `hidden` is no filter."""
    return row.get("isEmptyConversation") is True


should_hide = [i for i in hub_personal if i in personal and personal_empty(personal[i])]
hidden_missing = [i for i, r in personal.items()
                  if r.get("hidden") is True and not personal_empty(r)
                  and r.get("threadType") not in ("topic", "space") and i not in hub_personal]
print(f"personal: hub cache {len(hub_personal)} | csa rows {len(personal)}"
      f" | empty still cached {len(should_hide)} | hidden chats missing {len(hidden_missing)}"
      f" | stale {len(stale)}")
red |= bool(stale or should_hide or hidden_missing)

print("RED" if red else "GREEN")
sys.exit(1 if red else 0)
