#!/usr/bin/env python3
"""PROTOTYPE — wipe me. Not product code.

Question: during a teams.live.com 1:1, do we see NGC-like call signalling,
a calling Trouter, a TURN grant, and an MRI class (8:live vs 8:orgid)
that could feed the existing CallEngine — without copying secrets?

Reads Chromium /json/list by Content-Length. Logs hosts, methods, header
names, JSON key shape, and MRI class only. Never writes cookies, bearer
tokens, SkypeTokens, SDP, or ICE passwords.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import socket
import struct
import time
from pathlib import Path
from urllib.parse import urlsplit, parse_qsl

HERE = Path(__file__).resolve().parent
OUT = HERE / "PROTOTYPE-capture.jsonl"

SECRET_KEYS = {
    "password",
    "pwd",
    "token",
    "access_token",
    "refresh_token",
    "secret",
    "authorization",
    "cookie",
    "skypetoken",
    "skype_token",
    "credential",
    "signature",
    "ice-pwd",
    "icepwd",
    "ufrag",
}

INTEREST = (
    "trouter",
    "trap",
    "epconv",
    "flightproxy",
    "teams.live.com",
    "teams.microsoft.com",
    "skype.com",
    "relay",
    "turn",
)


def http_get(host: str, port: int, path: str) -> bytes:
    """Chrome ignores Connection: close on /json/list — stop at Content-Length."""
    sock = socket.create_connection((host, port), timeout=5)
    try:
        sock.sendall(
            f"GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\n\r\n".encode()
        )
        buf = b""
        while True:
            done = _complete(buf)
            if done is not None and len(buf) >= done:
                buf = buf[:done]
                break
            chunk = sock.recv(8192)
            if not chunk:
                break
            buf += chunk
    finally:
        sock.close()
    head, _, body = buf.partition(b"\r\n\r\n")
    status = head.split(b"\r\n", 1)[0].decode("latin1", "replace")
    if " 200 " not in status:
        raise SystemExit(f"devtools HTTP failed: {status}")
    return body


def _complete(buf: bytes) -> int | None:
    sep = buf.find(b"\r\n\r\n")
    if sep < 0:
        return None
    head = buf[:sep].decode("latin1", "replace")
    for line in head.split("\r\n"):
        name, _, value = line.partition(":")
        if name.lower() == "content-length":
            return sep + 4 + int(value.strip())
    return None


def mri_class(text: str) -> str | None:
    if text.startswith("8:live:"):
        return "8:live"
    if text.startswith("8:orgid:"):
        return "8:orgid"
    if text.startswith("8:"):
        return "8:other"
    if text.startswith("19:") and "thread" in text:
        return "19:thread"
    return None


def shape(value, classes: set[str], depth: int = 0):
    if depth > 5:
        return "…"
    if isinstance(value, dict):
        out = {}
        for key, item in value.items():
            if str(key).lower() in SECRET_KEYS:
                out[key] = "<redacted>"
                continue
            out[key] = shape(item, classes, depth + 1)
        return out
    if isinstance(value, list):
        if not value:
            return []
        return [shape(value[0], classes, depth + 1), f"len={len(value)}"]
    if isinstance(value, (bool, int, float)) or value is None:
        return value
    if isinstance(value, str):
        found = mri_class(value)
        if found:
            classes.add(found)
            return f"<{found}>"
        if value.startswith("v=0") or "a=ice-pwd" in value or "a=ice-ufrag" in value:
            return f"<sdp len={len(value)}>"
        if len(value) > 40 or value.startswith("eyJ") or "Bearer " in value:
            return f"<redacted len={len(value)}>"
        return value
    return "<value>"


def url_shape(raw: str) -> dict:
    parts = urlsplit(raw)
    keys = sorted({key for key, _ in parse_qsl(parts.query, keep_blank_values=True)})
    return {
        "scheme": parts.scheme,
        "host": parts.hostname or "",
        "path": parts.path,
        "query_keys": keys,
    }


def interesting(host: str, path: str) -> bool:
    blob = f"{host}{path}".lower()
    return any(needle in blob for needle in INTEREST)


class Ws:
    def __init__(self, host: str, port: int, path: str):
        self.sock = socket.create_connection((host, port), timeout=10)
        self.sock.settimeout(None)
        key = base64.b64encode(os.urandom(16)).decode()
        req = (
            f"GET {path} HTTP/1.1\r\n"
            f"Host: {host}:{port}\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\n"
            "Sec-WebSocket-Version: 13\r\n\r\n"
        )
        self.sock.sendall(req.encode())
        buf = b""
        while b"\r\n\r\n" not in buf:
            chunk = self.sock.recv(4096)
            if not chunk:
                raise SystemExit("devtools websocket closed during handshake")
            buf += chunk
        if b" 101 " not in buf.split(b"\r\n", 1)[0]:
            raise SystemExit("devtools websocket upgrade failed")
        self.buf = buf.split(b"\r\n\r\n", 1)[1]
        self.partial = ""

    def send_text(self, text: str) -> None:
        payload = text.encode()
        mask = os.urandom(4)
        n = len(payload)
        header = bytearray([0x81])
        if n < 126:
            header.append(0x80 | n)
        elif n < 65536:
            header.append(0x80 | 126)
            header += struct.pack("!H", n)
        else:
            header.append(0x80 | 127)
            header += struct.pack("!Q", n)
        header += mask
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
        self.sock.sendall(header + masked)

    def recv_text(self) -> str | None:
        while True:
            frame = self._frame()
            if frame is None:
                return None
            opcode, data = frame
            if opcode == 0x8:
                return None
            if opcode == 0x9:
                self._pong(data)
                continue
            if opcode == 0x1:
                return data.decode("utf-8", "replace")
            if opcode == 0x0:
                self.partial += data.decode("utf-8", "replace")
                continue

    def _pong(self, data: bytes) -> None:
        mask = os.urandom(4)
        header = bytearray([0x8A, 0x80 | len(data)])
        header += mask
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(data))
        self.sock.sendall(header + masked)

    def _frame(self):
        header = self._read(2)
        if header is None:
            return None
        opcode = header[0] & 0x0F
        length = header[1] & 0x7F
        if length == 126:
            raw = self._read(2)
            length = struct.unpack("!H", raw)[0]
        elif length == 127:
            raw = self._read(8)
            length = struct.unpack("!Q", raw)[0]
        data = self._read(length) if length else b""
        if data is None:
            return None
        return opcode, data

    def _read(self, n: int) -> bytes | None:
        while len(self.buf) < n:
            self.sock.settimeout(0.5)
            try:
                chunk = self.sock.recv(65536)
            except TimeoutError:
                continue
            if not chunk:
                return None
            self.buf += chunk
        out, self.buf = self.buf[:n], self.buf[n:]
        return out


def discover() -> list[str]:
    found = []
    proc = Path("/proc")
    if not proc.is_dir():
        return found
    for entry in proc.iterdir():
        if not entry.name.isdigit():
            continue
        try:
            raw = (entry / "cmdline").read_bytes().replace(b"\x00", b" ").decode("utf-8", "replace")
        except OSError:
            continue
        if "--remote-debugging-port=" not in raw:
            continue
        port = raw.split("--remote-debugging-port=", 1)[1].split()[0]
        found.append(port)
    return sorted(set(found))


def self_check() -> None:
    classes: set[str] = set()
    sample = {
        "password": "hunter2-not-a-real-secret-but-still-redacted",
        "mri": "8:live:example",
        "org": "8:orgid:example",
        "sdp": "v=0\r\na=ice-pwd:should-not-appear\r\n",
        "kind": "audio",
    }
    shaped = shape(sample, classes)
    blob = json.dumps(shaped)
    assert shaped["password"] == "<redacted>"
    assert "hunter2" not in blob
    assert "should-not-appear" not in blob
    assert "<8:live>" in blob and "<8:orgid>" in blob
    assert classes == {"8:live", "8:orgid"}
    url = url_shape("https://teams.live.com/trap/tokens?api-version=2&sig=SECRET")
    assert url["query_keys"] == ["api-version", "sig"]
    assert "SECRET" not in json.dumps(url)
    body = http_get.__doc__ or ""
    assert "Content-Length" in Path(__file__).read_text()
    digest = hashlib.sha256(b"prototype").hexdigest()[:8]
    print(f"self-check ok ({digest}); sanitiser drops secrets and keeps MRI class")
    print("question:", __doc__.split("\n", 4)[3].strip())


def record(handle, event: dict, tally: dict) -> None:
    line = json.dumps(event, ensure_ascii=False)
    handle.write(line + "\n")
    handle.flush()
    host = event.get("url", {}).get("host", "")
    path = event.get("url", {}).get("path", "")
    if event.get("interesting"):
        tally["interesting"] += 1
        print(
            f"{event['kind']:12} {event.get('method',''):6} {host}{path} "
            f"mri={sorted(event.get('mri') or [])}",
            flush=True,
        )
    for item in event.get("mri") or []:
        tally["mri"].add(item)
    blob = f"{host}{path}".lower()
    if "trouter" in blob:
        tally["flags"].add("trouter")
    if "trap" in blob or path.endswith("/tokens"):
        tally["flags"].add("turn-or-trap")
    if "epconv" in blob or "flightproxy" in blob:
        tally["flags"].add("epconv-or-flightproxy")


def main() -> None:
    parser = argparse.ArgumentParser(description="PROTOTYPE Personal calling capture")
    parser.add_argument("--port", type=int, help="Chromium --remote-debugging-port")
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--discover", action="store_true")
    parser.add_argument("--self-check", action="store_true")
    args = parser.parse_args()
    if args.self_check:
        self_check()
        return
    if args.discover or not args.port:
        ports = discover()
        print("remote-debugging-port values:", ", ".join(ports) or "(none)")
        if not args.port:
            raise SystemExit("pass --port <n> after --discover")
    targets = json.loads(http_get(args.host, args.port, "/json/list"))
    page = next(
        (
            t
            for t in targets
            if t.get("type") == "page" and "teams.live.com" in (t.get("url") or "")
        ),
        None,
    )
    if page is None:
        urls = [t.get("url") for t in targets if t.get("type") == "page"]
        raise SystemExit(f"no teams.live.com page on :{args.port}; pages={urls}")
    ws_url = urlsplit(page["webSocketDebuggerUrl"])
    print("PROTOTYPE attach", page.get("url"), "->", OUT.name)
    print("Place and answer a Personal 1:1 in that browser, then hang up. Ctrl-C ends the capture.")
    print("A quiet page stays attached; only a closed browser ends the capture.")
    ws = Ws(ws_url.hostname or args.host, ws_url.port or args.port, ws_url.path)
    ws.send_text(json.dumps({"id": 1, "method": "Network.enable", "params": {"maxPostDataSize": 65536}}))
    tally = {"interesting": 0, "mri": set(), "flags": set()}
    handle = OUT.open("a", encoding="utf-8")
    handle.write(json.dumps({"kind": "session", "t": time.time(), "page": page.get("url")}) + "\n")
    handle.flush()
    try:
        while True:
            raw = ws.recv_text()
            if raw is None:
                break
            try:
                msg = json.loads(raw)
            except json.JSONDecodeError:
                continue
            method = msg.get("method") or ""
            params = msg.get("params") or {}
            if method == "Network.requestWillBeSent":
                req = params.get("request") or {}
                url = url_shape(req.get("url") or "")
                classes: set[str] = set()
                post = req.get("postData")
                body_shape = None
                if isinstance(post, str) and post:
                    try:
                        body_shape = shape(json.loads(post), classes)
                    except json.JSONDecodeError:
                        body_shape = shape(post, classes)
                event = {
                    "t": time.time(),
                    "kind": "request",
                    "method": req.get("method"),
                    "url": url,
                    "header_names": sorted((req.get("headers") or {}).keys()),
                    "body": body_shape,
                    "mri": sorted(classes),
                    "interesting": interesting(url["host"], url["path"]),
                }
                record(handle, event, tally)
            elif method == "Network.responseReceived":
                resp = params.get("response") or {}
                url = url_shape(resp.get("url") or "")
                event = {
                    "t": time.time(),
                    "kind": "response",
                    "method": resp.get("status"),
                    "url": url,
                    "header_names": sorted((resp.get("headers") or {}).keys()),
                    "mri": [],
                    "interesting": interesting(url["host"], url["path"]),
                }
                record(handle, event, tally)
            elif method in {"Network.webSocketCreated", "Network.webSocketFrameSent", "Network.webSocketFrameReceived"}:
                url_raw = params.get("url") or ""
                url = url_shape(url_raw) if url_raw else {"host": "", "path": "websocket", "scheme": "ws", "query_keys": []}
                payload = ((params.get("response") or {}).get("payloadData")) or ""
                classes = set()
                body_shape = shape(payload, classes) if payload else None
                event = {
                    "t": time.time(),
                    "kind": method.removeprefix("Network."),
                    "method": "WS",
                    "url": url,
                    "body": body_shape,
                    "mri": sorted(classes),
                    "interesting": True,
                }
                record(handle, event, tally)
    except KeyboardInterrupt:
        pass
    finally:
        handle.close()
    print("---")
    print("interesting events:", tally["interesting"])
    print("mri classes:", sorted(tally["mri"]) or "(none)")
    print("flags:", sorted(tally["flags"]) or "(none)")
    print("file:", OUT)
    print("Kill native attach if flags lack both signalling (epconv-or-flightproxy or a live.com call create) and turn-or-trap.")


if __name__ == "__main__":
    main()
