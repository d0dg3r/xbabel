window.xbabel = window.xbabel || {};

function xbabelServices() {
  const bag = window.msTeamsCalling;
  if (!bag) return null;
  const ref = Object.values(bag)[0];
  if (!ref) return null;
  if (typeof ref.deref === "function") return ref.deref();
  return ref;
}

function xbabelNotReady() {
  return { ok: false, error: "Teams-Seite nicht bereit" };
}

function xbabelMapPresence(raw) {
  const text = String(raw || "").toLowerCase();
  if (!text) return null;
  if (text.includes("call") || text.includes("anruf")) return "in_call";
  if (text.includes("busy") || text.includes("beschäftigt") || text.includes("belegt") || text.includes("dnd") || text.includes("nicht stören")) return "busy";
  if (text.includes("away") || text.includes("abwesend") || text.includes("berightback")) return "away";
  if (text.includes("offline")) return "offline";
  if (text.includes("available") || text.includes("verfügbar")) return "available";
  return null;
}

function xbabelThreadId(row) {
  const parts = [];
  const nodes = [row].concat(Array.from(row.querySelectorAll("*")));
  for (const el of nodes) {
    for (const name of ["data-fui-tree-item-value", "id", "data-tabster", "aria-labelledby"]) {
      const value = el.getAttribute(name);
      if (value) parts.push(value);
    }
  }
  const match = parts.join(" ").match(/(?:19|8|28|48):[^@\s"']+@[A-Za-z0-9._-]+/);
  return match ? match[0] : "";
}

function xbabelKind(itemType, id) {
  if (itemType === "channel") return "channel";
  if (itemType === "meeting_chat" || id.includes("@thread.tacv2")) return "meeting_chat";
  if (id.startsWith("28:")) return "bot";
  if (id.includes("@thread.v2")) return "group";
  return "direct";
}

window.xbabel.listConversations = function () {
  if (!xbabelServices()) return xbabelNotReady();
  const rail = document.querySelector('[data-tid="simple-collab-dnd-rail"]');
  if (!rail) return xbabelNotReady();
  const conversations = [];
  for (const row of rail.querySelectorAll("[data-item-type]")) {
    const itemType = row.getAttribute("data-item-type") || "";
    if (itemType !== "chat" && itemType !== "muted-chat" && itemType !== "channel" && itemType !== "meeting_chat") {
      continue;
    }
    const id = xbabelThreadId(row);
    if (!id) continue;
    const titleNode = row.querySelector('[role="text"]');
    const title = titleNode ? titleNode.textContent.trim() : "";
    const unreadNode = row.querySelector('[data-tid="unread-badge"]');
    const unread = unreadNode ? Number(unreadNode.textContent.trim()) || 0 : 0;
    let latest = "";
    for (const el of row.querySelectorAll("*")) {
      if (el.children && el.children.length) continue;
      const text = (el.textContent || "").trim();
      if (!text || text === title || /^\d{1,4}$/.test(text)) continue;
      if (text.length > latest.length) latest = text;
    }
    const presenceNode = row.querySelector('[data-tid="presence-badge"]');
    const presence = presenceNode ? xbabelMapPresence(presenceNode.getAttribute("aria-label")) : null;
    const rowValue = {
      id: id,
      kind: xbabelKind(itemType, id),
      title: title,
      unread: unread,
      latest_line: latest,
    };
    if (presence) rowValue.presence = presence;
    conversations.push(rowValue);
  }
  return { conversations: conversations };
};

function xbabelFindRow(id) {
  const rail = document.querySelector('[data-tid="simple-collab-dnd-rail"]');
  if (!rail) return null;
  for (const row of rail.querySelectorAll("[data-item-type]")) {
    if (xbabelThreadId(row) === id) return row;
  }
  return null;
}

async function xbabelOpenThread(id) {
  const row = xbabelFindRow(id);
  const before = document.querySelector('[data-tid="chat-pane-message"]');
  const beforeMid = before ? before.getAttribute("data-mid") : "";
  if (row && typeof row.click === "function") row.click();
  let nodes = [];
  for (let attempt = 0; attempt < 20; attempt += 1) {
    nodes = document.querySelectorAll('[data-tid="chat-pane-message"]');
    const first = nodes && nodes[0];
    const mid = first ? first.getAttribute("data-mid") : "";
    if (first && (!beforeMid || mid !== beforeMid)) return nodes;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  return nodes;
}

window.xbabel.latestMessages = async function (id) {
  if (!xbabelServices()) return xbabelNotReady();
  const nodes = await xbabelOpenThread(id);
  const lines = [];
  for (const el of nodes) {
    const body = (el.textContent || "").trim();
    if (!body) continue;
    lines.push({ id: el.getAttribute("data-mid") || String(lines.length), body: body });
  }
  return lines;
};

window.xbabel.sendText = async function (id, text) {
  const live = xbabelServices();
  if (!live || !live.messageService || typeof live.messageService.createMessage !== "function") {
    return xbabelNotReady();
  }
  try {
    await live.messageService.createMessage({
      conversationId: id,
      messageBody: text,
      clientId: "xbabel-" + Date.now(),
      isHtml: false,
    });
    return { ok: true };
  } catch (_) {
    return { ok: false, error: "Teams-Befehl fehlgeschlagen" };
  }
};

window.xbabel.markRead = async function (id) {
  const row = xbabelFindRow(id);
  if (!row) return xbabelNotReady();
  if (typeof row.click === "function") row.click();
  return { ok: true };
};

window.xbabel.presence = function () {
  const live = xbabelServices();
  if (!live || !live.presenceService || typeof live.presenceService.getPresence !== "function") {
    return xbabelNotReady();
  }
  const raw = live.presenceService.getPresence();
  const text = typeof raw === "string" ? raw : raw && (raw.availability || raw.presence || raw.status);
  const mapped = xbabelMapPresence(text);
  return mapped || xbabelNotReady();
};

function xbabelActiveCallState(live) {
  if (!live || !live.activeCallsService || typeof live.activeCallsService.getActiveCalls !== "function") {
    return null;
  }
  const calls = live.activeCallsService.getActiveCalls() || [];
  if (!calls.length) return "ended";
  const first = calls[0] || {};
  const raw = String(first.state || first.status || first.phase || "").toLowerCase();
  if (raw.includes("ring") || raw.includes("incoming")) return "ringing_incoming";
  if (raw.includes("dial") || raw.includes("outgoing") || raw.includes("connecting")) return "dialing";
  if (raw.includes("end") || raw.includes("idle")) return "ended";
  return "connected";
}

function xbabelToggleLocalMute() {
  const button =
    document.querySelector('[data-tid="toggle-mute"]') ||
    document.querySelector('[aria-label*="Stumm"]') ||
    document.querySelector('[aria-label*="Mute"]') ||
    document.querySelector('[aria-label*="Unmute"]');
  if (!button || typeof button.click !== "function") return false;
  button.click();
  return true;
}

window.xbabel.call = async function (action, conversationId) {
  const live = xbabelServices();
  if (!live) return xbabelNotReady();
  const calling = live.callingService || {};
  try {
    if (action === "state") {
      const state = xbabelActiveCallState(live);
      if (!state) return xbabelNotReady();
      return { state: state };
    }
    if (action === "place") {
      if (!conversationId || typeof calling.startCall !== "function") {
        return { ok: false, error: "Teams-Anruf nicht verfügbar" };
      }
      await calling.startCall({ conversationId: conversationId });
      const state = xbabelActiveCallState(live) || "dialing";
      return { state: state };
    }
    if (action === "answer") {
      if (typeof calling.acceptCall !== "function") {
        return { ok: false, error: "Teams-Anruf nicht verfügbar" };
      }
      await calling.acceptCall();
      return { state: xbabelActiveCallState(live) || "connected" };
    }
    if (action === "hangup") {
      if (typeof calling.leaveCall !== "function") {
        return { ok: false, error: "Teams-Anruf nicht verfügbar" };
      }
      await calling.leaveCall();
      return { state: xbabelActiveCallState(live) || "ended" };
    }
    if (action === "reject") {
      if (typeof calling.rejectCall === "function") {
        await calling.rejectCall();
      } else if (typeof calling.dismissCall === "function") {
        await calling.dismissCall();
      } else if (typeof calling.leaveCall === "function") {
        await calling.leaveCall();
      } else {
        return { ok: false, error: "Teams-Anruf nicht verfügbar" };
      }
      const state = xbabelActiveCallState(live);
      if (state && state !== "ended" && state !== "ringing_incoming") {
        return { ok: false, error: "Teams-Anruf nicht beendet" };
      }
      return { state: "ended" };
    }
    if (action === "mute" || action === "unmute") {
      if (!xbabelToggleLocalMute()) {
        return { ok: false, error: "Teams-Mikrofon nicht verfügbar" };
      }
      return { state: xbabelActiveCallState(live) || "connected" };
    }
    return { ok: false, error: "Unbekannte Call-Aktion" };
  } catch (_) {
    return { ok: false, error: "Teams-Anruf fehlgeschlagen" };
  }
};
