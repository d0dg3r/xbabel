use std::process::Command;

use xbabel_core::{AccountId, ContextKind, ConversationKind, PresenceStatus};
use xbabel_teams::chats::{
    command_from_bridge, conversations_from_bridge, messages_from_bridge, presence_from_bridge,
};

fn run_bridge(scenario: &str) -> serde_json::Value {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/page_bridge.js");
    let harness = r#"
const fs = require("fs");
const scenario = process.argv[1];
const { document, window } = fakePage(scenario);
global.document = document;
global.window = window;
eval(fs.readFileSync(process.argv[2], "utf8"));
const list = window.xbabel.listConversations();
const presence = window.xbabel.presence();
console.log(JSON.stringify({ list, presence }));

function fakePage(which) {
  const bag = which === "down"
    ? { deref() { return null; } }
    : { deref() { return { presenceService: { getPresence() { return "Available"; } } }; } };
  const rail = node({ "data-tid": "simple-collab-dnd-rail" }, [
    chatRow("chat", "row-ada", "OneGQL 19:ada@unq.gbl.spaces", "Ada", "hi", "2", "Busy"),
    chatRow("muted-chat", "row-ops", "OneGQL 19:ops@thread.v2", "Ops", "", "", ""),
    chatRow("channel", "row-gen", "OneGQL 19:gen@thread.tacv2", "General", "no", "4", ""),
  ]);
  const document = {
    querySelector(sel) { return walk(rail, sel)[0] || null; },
    querySelectorAll(sel) { return walk(rail, sel); },
  };
  return { document, window: { msTeamsCalling: { acct: bag }, document } };
}

function chatRow(itemType, elementId, blob, title, latest, unread, presence) {
  const kids = [node({ role: "text" }, [], title)];
  if (latest) kids.push(node({}, [], latest));
  if (unread) kids.push(node({ "data-tid": "unread-badge" }, [], unread));
  if (presence) kids.push(node({ "data-tid": "presence-badge", "aria-label": presence }, []));
  return node({
    id: elementId,
    "data-item-type": itemType,
    "data-fui-tree-item-value": blob,
  }, kids);
}

function node(attrs, children, text) {
  const self = {
    attrs,
    children,
    text: text || "",
    get textContent() { return this.text || this.children.map(c => c.textContent).join(" "); },
    getAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attrs, name) ? this.attrs[name] : null; },
    querySelector(sel) { return this.querySelectorAll(sel)[0] || null; },
    querySelectorAll(sel) { return walk(this, sel); },
  };
  return self;
}

function walk(root, sel) {
  const found = [];
  const visit = (el) => {
    if (matches(el, sel)) found.push(el);
    for (const child of el.children) visit(child);
  };
  visit(root);
  return found;
}

function matches(el, sel) {
  if (sel === "*") return true;
  const attr = sel.match(/^\[([^=\]]+)="([^"]+)"\]$/);
  if (attr) return el.getAttribute(attr[1]) === attr[2];
  const bare = sel.match(/^\[([^\]]+)\]$/);
  if (bare) return el.getAttribute(bare[1]) !== null;
  return false;
}
"#;
    let output = Command::new("node")
        .arg("-e")
        .arg(harness)
        .arg(scenario)
        .arg(script)
        .output()
        .expect("node runs the page bridge");
    assert!(
        output.status.success(),
        "bridge failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("bridge json")
}

#[test]
fn page_bridge_lists_chats_and_presence_and_fails_closed() {
    let account = AccountId("teams:org:1".into());
    let up = run_bridge("up");
    let chats = conversations_from_bridge(&up["list"], &account, ContextKind::Work).expect("list");
    assert_eq!(chats.len(), 2);
    assert_eq!(chats[0].id, "19:ada@unq.gbl.spaces");
    assert_eq!(chats[0].kind, ConversationKind::Direct);
    assert_eq!(chats[0].title, "Ada");
    assert_eq!(chats[0].unread_count, 2);
    assert_eq!(chats[0].latest_line, "hi");
    assert_eq!(chats[0].presence, Some(PresenceStatus::Busy));
    assert_eq!(chats[1].id, "19:ops@thread.v2");
    assert_eq!(chats[1].kind, ConversationKind::Group);
    assert_eq!(chats[1].title, "Ops");
    assert_eq!(chats[1].unread_count, 0);
    assert_eq!(
        presence_from_bridge(&up["presence"]).expect("presence"),
        PresenceStatus::Available
    );

    let down = run_bridge("down");
    let err = conversations_from_bridge(&down["list"], &account, ContextKind::Work)
        .expect_err("down session");
    assert!(err.message.contains("nicht bereit"));
}

fn run_thread(scenario: &str) -> serde_json::Value {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/page_bridge.js");
    let harness = r#"
const fs = require("fs");
const scenario = process.argv[1];
const ada = "19:ada@unq.gbl.spaces";
let openId = "";
let sent = null;
let readId = "";
const pane = {
  [ada]: [node({ "data-tid": "chat-pane-message", "data-mid": "m1" }, [], "latest page")],
};
const row = node({
  id: "row-ada",
  "data-item-type": "chat",
  "data-fui-tree-item-value": "OneGQL " + ada,
}, [node({ role: "text" }, [], "Ada")]);
row.click = () => { openId = ada; readId = ada; };
const rail = node({ "data-tid": "simple-collab-dnd-rail" }, [row]);
const document = {
  querySelector(sel) { return walk(rail, sel)[0] || null; },
  querySelectorAll(sel) {
    if (sel === '[data-tid="chat-pane-message"]') return openId ? pane[openId] : [];
    return walk(rail, sel);
  },
};
const window = {
  document,
  msTeamsCalling: {
    acct: {
      deref() {
        return {
          presenceService: { getPresence() { return "Available"; } },
          messageFetchService: {
            async getReplyChains() {
              return { replyChains: [{ messages: [{ skypeguid: "stripped" }] }] };
            },
          },
          messageService: {
            createMessage(input) {
              if (scenario === "fail") return Promise.reject(new Error("nope"));
              sent = input;
              return Promise.resolve({ ok: true });
            },
          },
        };
      },
    },
  },
};
global.document = document;
global.window = window;
eval(fs.readFileSync(process.argv[2], "utf8"));
(async () => {
  const messages = await window.xbabel.latestMessages(ada);
  const sentResult = await window.xbabel.sendText(ada, "hello");
  const readResult = await window.xbabel.markRead(ada);
  console.log(JSON.stringify({
    messages,
    sent: sentResult,
    sentTo: sent && sent.conversationId,
    sentBody: sent && sent.messageBody,
    read: readResult,
    readId,
  }));
})();

function node(attrs, children, text) {
  const self = {
    attrs, children, text: text || "",
    get textContent() { return this.text || this.children.map(c => c.textContent).join(" "); },
    getAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attrs, name) ? this.attrs[name] : null; },
    querySelector(sel) { return this.querySelectorAll(sel)[0] || null; },
    querySelectorAll(sel) { return walk(this, sel); },
  };
  return self;
}
function walk(root, sel) {
  const found = [];
  const visit = (el) => {
    if (matches(el, sel)) found.push(el);
    for (const child of el.children || []) visit(child);
  };
  visit(root);
  return found;
}
function matches(el, sel) {
  if (sel === "*") return true;
  const attr = sel.match(/^\[([^=\]]+)="([^"]+)"\]$/);
  if (attr) return el.getAttribute(attr[1]) === attr[2];
  const bare = sel.match(/^\[([^\]]+)\]$/);
  if (bare) return el.getAttribute(bare[1]) !== null;
  return false;
}
"#;
    let output = Command::new("node")
        .arg("-e")
        .arg(harness)
        .arg(scenario)
        .arg(script)
        .output()
        .expect("node runs the thread bridge");
    assert!(
        output.status.success(),
        "thread bridge failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("thread json")
}

fn run_calls(scenario: &str) -> serde_json::Value {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/page_bridge.js");
    let harness = r#"
const fs = require("fs");
const scenario = process.argv[1];
const ada = "19:ada@unq.gbl.spaces";
let calls = [];
let muteClicks = 0;
const mute = node({ "data-tid": "toggle-mute" }, []);
mute.click = () => { muteClicks += 1; };
const document = {
  querySelector(sel) { return sel.includes("toggle-mute") ? mute : null; },
  querySelectorAll() { return []; },
};
const callingService = {
  async startCall(input) {
    if (scenario === "missing") throw new Error("missing");
    calls = [{ state: "dialing", conversationId: input.conversationId }];
  },
  async acceptCall() { calls = [{ state: "connected" }]; },
  async leaveCall() { calls = []; },
  async rejectCall() { calls = []; },
};
const window = {
  document,
  msTeamsCalling: {
    acct: {
      deref() {
        if (scenario === "down") return null;
        return {
          callingService: scenario === "missing-actions" ? {} : callingService,
          activeCallsService: {
            getActiveCalls() { return calls.slice(); },
          },
        };
      },
    },
  },
};
global.document = document;
global.window = window;
eval(fs.readFileSync(process.argv[2], "utf8"));
(async () => {
  if (scenario === "missing-actions" || scenario === "down") {
    const missing = await window.xbabel.call("place", ada);
    console.log(JSON.stringify({ missing, muteClicks }));
    return;
  }
  const place = await window.xbabel.call("place", ada);
  const afterPlace = await window.xbabel.call("state");
  const answer = await window.xbabel.call("answer");
  const mute = await window.xbabel.call("mute");
  const unmute = await window.xbabel.call("unmute");
  const hangup = await window.xbabel.call("hangup");
  calls = [{ state: "ringing_incoming" }];
  const reject = await window.xbabel.call("reject");
  console.log(JSON.stringify({
    place, afterPlace, answer, mute, unmute, hangup, reject, muteClicks,
  }));
})();

function node(attrs, children, text) {
  return {
    attrs, children: children || [], text: text || "",
    get textContent() { return this.text; },
    getAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attrs, name) ? this.attrs[name] : null; },
    querySelector() { return null; },
    querySelectorAll() { return []; },
  };
}
"#;
    let output = Command::new("node")
        .arg("-e")
        .arg(harness)
        .arg(scenario)
        .arg(script)
        .output()
        .expect("node runs the call bridge");
    assert!(
        output.status.success(),
        "call bridge failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("call json")
}

#[test]
fn page_bridge_drives_org_call_controls_and_fails_closed() {
    use xbabel_core::CallState;
    use xbabel_teams::chats::parse_call_state;

    let up = run_calls("up");
    assert_eq!(
        parse_call_state(&up["place"]).expect("place"),
        CallState::Dialing
    );
    assert_eq!(
        parse_call_state(&up["afterPlace"]).expect("state"),
        CallState::Dialing
    );
    assert_eq!(
        parse_call_state(&up["answer"]).expect("answer"),
        CallState::Connected
    );
    assert_eq!(
        parse_call_state(&up["mute"]).expect("mute"),
        CallState::Connected
    );
    assert_eq!(
        parse_call_state(&up["unmute"]).expect("unmute"),
        CallState::Connected
    );
    assert_eq!(up["muteClicks"], 2);
    assert_eq!(
        parse_call_state(&up["hangup"]).expect("hangup"),
        CallState::Ended
    );
    assert_eq!(
        parse_call_state(&up["reject"]).expect("reject"),
        CallState::Ended
    );

    let missing = run_calls("missing-actions");
    assert_eq!(missing["missing"]["ok"], false);
    assert!(
        missing["missing"]["error"]
            .as_str()
            .unwrap_or_default()
            .contains("nicht verfügbar")
    );

    let down = run_calls("down");
    assert_eq!(down["missing"]["ok"], false);
}

#[test]
fn page_bridge_reads_sends_and_marks_the_open_thread() {
    let up = run_thread("up");
    let lines = messages_from_bridge(&up["messages"]).expect("messages");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].id, "m1");
    assert_eq!(lines[0].body, "latest page");
    command_from_bridge(&up["sent"]).expect("send");
    assert_eq!(up["sentTo"], "19:ada@unq.gbl.spaces");
    assert_eq!(up["sentBody"], "hello");
    command_from_bridge(&up["read"]).expect("read");
    assert_eq!(up["readId"], "19:ada@unq.gbl.spaces");

    let failed = run_thread("fail");
    let err = command_from_bridge(&failed["sent"]).expect_err("failed send");
    assert!(err.message.contains("fehlgeschlagen"));
}
