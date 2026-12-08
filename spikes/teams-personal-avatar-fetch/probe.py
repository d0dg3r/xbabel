#!/usr/bin/env python3
"""PROTOTYPE — throwaway. Not product code.

Frage: Kommt man aus dem angemeldeten teams.live.com-Seitenkontext an die
Bild-Bytes von Consumer-Avataren (substrate imageUri), obwohl derselbe Abruf
per curl ausserhalb des Browsers "The network is busy" liefert?

Aufruf (Chromium der laufenden App, Teams-Personal-Profil, Debug-Port):
    python3 -I spikes/teams-personal-avatar-fetch/probe.py <cdp-port> <mri> [<mri> ...]

Gibt nur Status, Content-Type, Bytegroessen, Header-Namen und Token-*Ziele*
aus — niemals Token-Werte.
"""

import asyncio
import base64
import os
import json
import sys
import urllib.request

import websockets

# --- Seiten-Skript: laeuft im teams.live.com-Kontext -----------------------
PAGE_JS = r"""
(async (mris) => {
  const out = { observed: [], imgs: [], tokens: [], profiles: [], attempts: [], dumps: {} };
  const redact = (u) => String(u)
    .replace(/cid[:.][0-9a-fA-F]{16}/g, "cid:<CID>")
    .replace(/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/gi, "<GUID>")
    .slice(0, 160);

  // A) Was hat Teams selbst fuer Bilder geladen?
  for (const e of performance.getEntriesByType("resource")) {
    if (/profile|picture|image|avatar|photo|usertile|substrate|storage\.live/i.test(e.name)) {
      out.observed.push(`${e.initiatorType} ${redact(e.name)} size=${e.transferSize}`);
    }
  }
  for (const img of document.querySelectorAll("img")) {
    const s = img.currentSrc || img.src || "";
    out.imgs.push(s.startsWith("blob:") ? "blob:" : s.startsWith("data:") ? "data:" : redact(s));
  }

  // Token-Kandidaten aus dem MSAL-localStorage (nur Ziele ausgeben)
  const now = Date.now();
  const tok = {};
  for (let i = 0; i < localStorage.length; i++) {
    let e; try { e = JSON.parse(localStorage.getItem(localStorage.key(i))); } catch (_) { continue; }
    if (!e || e.credentialType !== "AccessToken" || !e.secret || Number(e.expiresOn) * 1000 <= now) continue;
    const t = String(e.target || "");
    out.tokens.push(t.slice(0, 120));
    if (/LiveProfileCard/i.test(t)) tok.lpc = e.secret;
    if (/substrate\.office\.com/i.test(t) && !tok.substrate) tok.substrate = e.secret;
    if (/auth\.fl\.teams\.microsoft\.com/i.test(t)) tok.auth = e.secret;
    if (/mtsvc\.fl\.teams\.microsoft\.com/i.test(t)) tok.mt = e.secret;
  }

  // SkypeToken wie in Spike teams-personal-call-attach
  let skype = (window.__rustyTeamsPersonalSkype && window.__rustyTeamsPersonalSkype.token) || null;
  if (!skype && tok.auth) {
    const r = await fetch("https://teams.live.com/api/auth/v2.0/authz/consumer", {
      method: "POST", credentials: "include",
      headers: { Authorization: "Bearer " + tok.auth, "Content-Type": "application/json" }, body: "{}" });
    if (r.ok) { const j = await r.json(); skype = j && j.skypeToken && j.skypeToken.skypetoken; }
  }

  // B) imageUri ueber fetchShortProfile holen
  const mtHeaders = { "Content-Type": "application/json" };
  if (skype) mtHeaders["X-Skypetoken"] = skype;
  if (tok.mt) mtHeaders["Authorization"] = "Bearer " + tok.mt;
  const pr = await fetch("https://teams.live.com/api/mt/beta/users/fetchShortProfile?isMailAddress=false&enableGuest=true&skypeTeamsInfo=true&canBeSmtpAddress=false&includeIBBarredUsers=false&includeDisabledAccounts=false&ggEnabled=true",
    { method: "POST", credentials: "include", headers: mtHeaders, body: JSON.stringify(mris) });
  const pj = await pr.json().catch(() => ({}));
  const arr = (pj && pj.value) || (Array.isArray(pj) ? pj : []);

  const probe = async (label, url, init) => {
    try {
      const r = await fetch(url, init);
      const buf = await r.arrayBuffer();
      const hdrs = [...r.headers.keys()].join(",");
      out.attempts.push(`${label}: status=${r.status} ct=${r.headers.get("content-type")} bytes=${buf.byteLength} proxyErr=${r.headers.get("x-proxyerrormessage")} hdrs=[${hdrs}]`);
    } catch (err) {
      out.attempts.push(`${label}: THROW ${String(err).slice(0, 120)}`);
    }
  };

  // C) Genau der Weg, den Teams fuer <img> nutzt: MT-Proxy + imageauth-Cookie
  const fp = async (label, url) => {
    try {
      const r = await fetch(url, { credentials: "include" });
      const buf = new Uint8Array(await r.arrayBuffer());
      let h = 0x811c9dc5; for (const b of buf) { h ^= b; h = Math.imul(h, 0x01000193) >>> 0; }
      out.attempts.push(`${label}: status=${r.status} ct=${r.headers.get("content-type")} bytes=${buf.byteLength} fnv32=${h.toString(16)}`);
      if (r.ok && /^image\//.test(r.headers.get("content-type") || "")) {
        let bin = ""; for (const b of buf) bin += String.fromCharCode(b);
        out.dumps[h.toString(16)] = btoa(bin);
      }
    } catch (err) { out.attempts.push(`${label}: THROW ${String(err).slice(0, 120)}`); }
  };
  for (const img of document.querySelectorAll("img")) {
    const s = img.currentSrc || img.src || "";
    if (/profilepicturev2/.test(s)) await fp(`dom-img ${redact(s).slice(0, 70)}`, s);
  }
  for (const item of arr) {
    const uri = String(item.imageUri || "");
    const mri = String(item.mri || "");
    const name = encodeURIComponent(String(item.displayName || ""));
    const built = `https://teams.live.com/api/mt/beta/users/${mri}/profilepicturev2?displayname=${name}&imageUri=${encodeURIComponent(uri)}&size=HR64x64`;
    await fp(`built ${mri.slice(0, 14)}… imageUri=${uri ? "yes" : "no"}`, built);
  }

  for (const item of arr) {
    const uri = String(item.imageUri || "");
    const cid = String(item.cid || "");
    out.profiles.push(`${String(item.mri || "").slice(0, 12)}… type=${item.type || ""} cid=${cid ? "yes" : "no"} imageUri=${redact(uri)}`);
    if (!uri.startsWith("https://")) continue;
    const anchor = cid ? `CID:${cid}` : "";
    await probe("plain+cookies", uri, { credentials: "include" });
    for (const [name, secret] of Object.entries(tok)) {
      if (name === "auth" || name === "mt") continue;
      await probe(`bearer:${name}`, uri, { headers: { Authorization: "Bearer " + secret } });
      if (anchor) await probe(`bearer:${name}+anchor`, uri,
        { headers: { Authorization: "Bearer " + secret, "X-AnchorMailbox": anchor } });
    }
    if (skype) await probe("skypetoken", uri, { headers: { "X-Skypetoken": skype } });
  }
  out.mt = `fetchShortProfile status=${pr.status} n=${arr.length} skype=${skype ? "yes" : "no"}`;
  return out;
})
"""


# --- CDP: Seite finden, Skript mit awaitPromise ausfuehren -----------------
async def main(port: int, mris: list[str]) -> None:
    targets = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json"))
    page = next(t for t in targets if t.get("type") == "page" and "teams.live.com" in t.get("url", ""))
    async with websockets.connect(page["webSocketDebuggerUrl"], max_size=None) as ws:
        expr = f"({PAGE_JS})({json.dumps(mris)})"
        await ws.send(json.dumps({"id": 1, "method": "Runtime.evaluate",
                                  "params": {"expression": expr, "awaitPromise": True, "returnByValue": True}}))
        while True:
            msg = json.loads(await ws.recv())
            if msg.get("id") == 1:
                break
    result = msg.get("result", {})
    if "exceptionDetails" in result:
        print("EXCEPTION", json.dumps(result["exceptionDetails"])[:400])
        return
    out = result["result"]["value"]
    for key in ("observed", "imgs", "tokens", "profiles"):
        print(f"== {key} ({len(out[key])})")
        for line in sorted(set(out[key]))[:40]:
            print("  ", line)
    print("==", out["mt"])
    dump_dir = os.environ.get("DUMP_DIR")
    if dump_dir:
        for name, b64 in out["dumps"].items():
            with open(os.path.join(dump_dir, f"{name}.jpg"), "wb") as fh:
                fh.write(base64.b64decode(b64))
        print(f"== dumped {len(out['dumps'])} images to {dump_dir}")
    print("== attempts")
    for line in out["attempts"]:
        print("  ", line)


if __name__ == "__main__":
    asyncio.run(main(int(sys.argv[1]), sys.argv[2:]))
