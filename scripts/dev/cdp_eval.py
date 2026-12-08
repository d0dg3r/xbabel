#!/usr/bin/env python3
"""Read-only Runtime.evaluate against the Teams page of a running xbabel session.

Usage: cdp_eval.py <cdp-port> <js-file>   -> prints the JSON result value.
Needs the python `websocket-client` package. Sends no input and stores nothing;
see docs/agents/teams-live-probes.md.
"""
import json
import sys
import urllib.request

import websocket

port, js_file = sys.argv[1], sys.argv[2]
pages = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json/list"))
page = next(p for p in pages if p["type"] == "page" and "teams" in p["url"])
ws = websocket.create_connection(page["webSocketDebuggerUrl"], timeout=60, suppress_origin=True)
with open(js_file) as handle:
    expression = handle.read()
ws.send(json.dumps({"id": 1, "method": "Runtime.evaluate", "params": {
    "expression": expression, "returnByValue": True, "awaitPromise": True}}))
while True:
    msg = json.loads(ws.recv())
    if msg.get("id") == 1:
        break
res = msg.get("result", {})
if "exceptionDetails" in res:
    print("EXCEPTION", json.dumps(res["exceptionDetails"])[:2000], file=sys.stderr)
    sys.exit(1)
print(json.dumps(res.get("result", {}).get("value"), ensure_ascii=False, indent=1))
