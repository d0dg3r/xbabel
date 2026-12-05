"""DEBUG throwaway: print counts only, never titles or message text."""

import collections
import json
import sys

org_path, personal_path, hub_path = sys.argv[1:4]
hub_raw = open(hub_path).read().strip()
hub = {row["id"]: row for row in (json.loads(hub_raw) if hub_raw else [])}


def bucket(c):
    tt = c["threadType"]
    pt = c["productThreadType"]
    cid = c["id"]
    if cid.startswith("48:") or cid.startswith("28:") or (tt or "").startswith("streamof"):
        return "system"
    if tt in ("topic", "space") or pt in ("TeamsStandardChannel", "TeamsTeam", "TeamsPrivateChannel"):
        return "channel"
    if "meeting" in cid or (pt and "Meeting" in pt):
        return "meeting"
    return "chat"


red = False
for label, path in (("org", org_path), ("personal", personal_path)):
    convs = json.load(open(path))
    print(f"== {label}: Teams store {len(convs)}")
    kinds = collections.Counter((bucket(c), c["threadType"], c["productThreadType"]) for c in convs)
    for (b, tt, pt), n in sorted(kinds.items(), key=lambda x: (x[0][0], -x[1])):
        print(f"   {b:8} threadType={tt} productThreadType={pt}: {n}")
    for b in ("chat", "meeting"):
        everything = [c for c in convs if bucket(c) == b]
        hidden = [c for c in everything if c["hidden"] in (True, "true", "True")]
        shown_hidden = [c for c in hidden if c["id"] in hub]
        print(f"   {b}: Teams hidden {len(hidden)} | of those shown in xbabel {len(shown_hidden)}")
        wanted = [c for c in everything if c not in hidden]
        present = [c for c in wanted if c["id"] in hub]
        missing = [c for c in wanted if c["id"] not in hub]
        unnamed = [c for c in present if not hub[c["id"]]["named"]]
        teams_named = [c for c in unnamed if c["hasTopic"] or c["hasShortTitle"]]
        print(
            f"   {b}: Teams {len(wanted)} | in xbabel {len(present)} | missing {len(missing)}"
            f" | unnamed in xbabel {len(unnamed)} (Teams has a name for {len(teams_named)})"
        )
        if missing:
            mk = collections.Counter((c["threadType"], c["productThreadType"], c["lastMessageType"]) for c in missing)
            for k, n in mk.most_common(6):
                print(f"      missing {k}: {n}")
        if missing or teams_named:
            red = True

print("RED" if red else "GREEN")
sys.exit(1 if red else 0)
