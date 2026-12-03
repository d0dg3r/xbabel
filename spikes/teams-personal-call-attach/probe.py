#!/usr/bin/env python3
"""PROTOTYPE — wipe me. Not product code. Does not place a call.

Question: from the signed-in teams.live.com page, can page-fetch obtain a
TURN grant on edge.skype.com without IC3, and does the Org trap URL fail?

CallEngine::start is intentionally not called. It posts the hard-coded Org
epconv URL with the work IC3 scope, which this capture already showed is the
wrong host for Personal.
"""

from __future__ import annotations

import importlib.util
import json
import sys
from pathlib import Path
from urllib.parse import urlsplit

HERE = Path(__file__).resolve().parent
CAPTURE = HERE.parent / "teams-personal-calling-capture" / "capture.py"


def load_capture():
    spec = importlib.util.spec_from_file_location("cap", CAPTURE)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


PAGE = r"""
async (url) => {
  const cache = (window.__xbabelPrototypeSkype = window.__xbabelPrototypeSkype || {});
  const now = Date.now();
  if (!cache.token || !cache.expires || cache.expires <= now + 60000) {
    let bearer = null;
    for (let i = 0; i < localStorage.length; i++) {
      const key = localStorage.key(i);
      let entry;
      try { entry = JSON.parse(localStorage.getItem(key)); } catch (error) { continue; }
      if (!entry || entry.credentialType !== "AccessToken" || typeof entry.secret !== "string" || !entry.secret) continue;
      if (Number(entry.expiresOn) * 1000 <= now) continue;
      if (!/auth\.fl\.teams\.microsoft\.com/i.test(entry.target || "")) continue;
      bearer = entry.secret;
      break;
    }
    if (!bearer) return { step: "authz", status: 0, error: "no auth.fl bearer" };
    const authz = await fetch("https://teams.live.com/api/auth/v2.0/authz/consumer", {
      method: "POST",
      credentials: "include",
      headers: {
        Authorization: "Bearer " + bearer,
        "Content-Type": "application/json",
        "x-ms-client-type": "desktop",
        "x-ms-client-version": "27/24010100000"
      },
      body: "{}"
    });
    if (!authz.ok) return { step: "authz", status: authz.status };
    const answer = await authz.json();
    const skype = answer && answer.skypeToken && answer.skypeToken.skypetoken;
    if (typeof skype !== "string" || !skype) return { step: "authz", status: authz.status, error: "no skypetoken" };
    cache.token = skype;
    cache.expires = now + Number((answer.skypeToken && answer.skypeToken.expiresIn) || 3600) * 1000;
  }
  const response = await fetch(url, {
    method: "GET",
    credentials: "include",
    headers: {
      "X-Skypetoken": cache.token,
      "X-MS-Migration": "True",
      "Accept": "application/json",
      "api-version": "2"
    }
  });
  const text = await response.text();
  try {
    const body = JSON.parse(text);
    const tokens = Array.isArray(body.tokens) ? body.tokens : [];
    const first = tokens[0] || {};
    return {
      step: "trap",
      status: response.status,
      keys: Object.keys(body),
      tokenCount: tokens.length,
      tokenKeys: Object.keys(first),
      hasPassword: typeof first.password === "string" && first.password.length > 0,
      usernameLength: typeof first.username === "string" ? first.username.length : 0
    };
  } catch (error) {
    return { step: "trap", status: response.status, parse: false, bodyLength: text.length };
  }
}
"""


def evaluate(ws, expression: str):
    ws.send_text(json.dumps({
        "id": 1,
        "method": "Runtime.evaluate",
        "params": {"expression": expression, "awaitPromise": True, "returnByValue": True},
    }))
    while True:
        raw = ws.recv_text()
        if raw is None:
            raise SystemExit("devtools closed")
        message = json.loads(raw)
        if message.get("id") != 1:
            continue
        if "error" in message:
            raise SystemExit(message["error"])
        result = (message.get("result") or {}).get("result") or {}
        if result.get("subtype") == "error":
            raise SystemExit(result.get("description") or "page error")
        return result.get("value")


def main() -> None:
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 9334
    cap = load_capture()
    targets = json.loads(cap.http_get("127.0.0.1", port, "/json/list"))
    page = next((item for item in targets if item.get("type") == "page" and "teams.live.com" in (item.get("url") or "")), None)
    if page is None:
        raise SystemExit(f"no teams.live.com page on :{port}")
    ws_url = urlsplit(page["webSocketDebuggerUrl"])
    ws = cap.Ws(ws_url.hostname, ws_url.port or port, ws_url.path)
    print("PROTOTYPE page-fetch probe", page.get("url"))
    print("CallEngine not started (Org epconv + IC3 are hard-coded).")
    targets_to_try = [
        "https://edge.skype.com/trap/tokens?api-version=2",
        "https://teams.microsoft.com/trap/tokens?api-version=2",
    ]
    for url in targets_to_try:
        expression = f"({PAGE})({json.dumps(url)})"
        shape = evaluate(ws, expression)
        print(url.split("?", 1)[0], json.dumps(shape, sort_keys=True))


if __name__ == "__main__":
    main()
