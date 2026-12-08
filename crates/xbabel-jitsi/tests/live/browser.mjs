// Browser Participant for the ignored live test (tests/live.rs): headless Chromium, driven over CDP (Node >= 22, no deps).
// Fake camera + fake mic (Chromium's beep). Prints what the browser sees every 3 s:
// participants, inbound RTP (audio level from the Rust client), chat.
//
//   node browser.mjs <meeting-url> [seconds] [chat-text]
//   e.g. node browser.mjs 'https://localhost:8443/spike1' 60 'hi from browser'
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [url, secs = '60', chat] = process.argv.slice(2);
const p2p = process.env.P2P === '1';
const port = 9333 + Math.floor(Math.random() * 500);
const profile = mkdtempSync(join(process.env.SCRATCH || tmpdir(), 'jitsi-spike-chrome-'));
const hash = [
    'config.prejoinConfig.enabled=false',
    `config.p2p.enabled=${p2p}`,
    ...(p2p ? [ 'config.testing.forceInitiator=true' ] : []),
    'config.startWithVideoMuted=false',
    'config.startWithAudioMuted=false',
    'userInfo.displayName=%22Browser%22'
].join('&');
const chrome = spawn('chromium', [
    '--headless=new', `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`,
    '--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream',
    '--ignore-certificate-errors', '--autoplay-policy=no-user-gesture-required',
    '--no-first-run', 'about:blank'
], { stdio: 'ignore' });

const sleep = ms => new Promise(r => setTimeout(r, ms));
let target;
for (let i = 0; i < 50 && !target; i++) {
    await sleep(200);
    try {
        target = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find(t => t.type === 'page');
    } catch {}
}
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise(r => ws.addEventListener('open', r));
let n = 0;
const pending = new Map();
ws.addEventListener('message', ev => {
    const m = JSON.parse(ev.data);
    if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); }
});
const cdp = (method, params = {}) => new Promise(r => { const id = ++n; pending.set(id, r); ws.send(JSON.stringify({ id, method, params })); });
const evalJs = async expr => (await cdp('Runtime.evaluate', { expression: expr, awaitPromise: true, returnByValue: true })).result?.result?.value;

await cdp('Page.enable');
await cdp('Page.navigate', { url: `${url}#${hash}` });
console.log(`[browser] opened ${url} (p2p=${p2p})`);

const probe = `(async () => {
  const room = window.APP?.conference?._room;
  if (!room) return { state: 'no conference yet' };
  if (!window.__chat) {
    window.__chat = [];
    room.on('conference.messageReceived', (id, text) => window.__chat.push(id + ': ' + text));
  }
  // Headless jitsi-meet starts with 0 local tracks; publish fake mic + camera ourselves.
  if (!window.__published && room.getLocalTracks().length === 0) {
    window.__published = true;
    const tracks = await JitsiMeetJS.createLocalTracks({ devices: [ 'audio', 'video' ] });
    for (const t of tracks) await room.addTrack(t);
    // Moderator actions for refusal observations (env LOCK / LOBBY / E2EE).
    ${process.env.LOCK ? `await room.lock(${JSON.stringify(process.env.LOCK)});` : ''}
    ${process.env.LOBBY ? 'await room.enableLobby();' : ''}
    ${process.env.E2EE ? 'await room.toggleE2EE(true);' : ''}
  }
  const local = room.getLocalTracks().map(t => t.getType() + (t.isMuted() ? ':muted' : ':live'));
  const parts = room.getParticipants().map(p => ({ id: p.getId(), name: p.getDisplayName(),
    tracks: p.getTracks().map(t => t.getType() + (t.isMuted() ? ':muted' : ':live')) }));
  const out = [];
  const pc = room.jvbJingleSession?.peerconnection?.peerconnection;
  if (pc) {
    (await pc.getStats()).forEach(r => {
      if (r.type === 'inbound-rtp' && r.packetsReceived > 0)
        out.push('in ' + r.kind + ' ssrc=' + r.ssrc + ' pkts=' + r.packetsReceived
          + (r.kind === 'audio' ? ' level=' + (r.audioLevel ?? 0).toFixed(3) + ' energy=' + (r.totalAudioEnergy ?? 0).toFixed(3) : ' dec=' + r.framesDecoded));
      if (r.type === 'outbound-rtp')
        out.push('out ' + r.kind + ' pkts=' + r.packetsSent + (r.frameWidth ? ' ' + r.frameWidth + 'x' + r.frameHeight : ''));
    });
  }
  const chat = window.__chat.splice(0);
  return { me: room.myUserId(), local, jvb: pc?.connectionState, p2p: !!room.p2pJingleSession, parts, rtp: out, chat };
})()`;

const t0 = Date.now();
let chatSent = !chat;
while (Date.now() - t0 < Number(secs) * 1000) {
    await sleep(3000);
    const s = await evalJs(probe);
    console.log(`[browser ${((Date.now() - t0) / 1000).toFixed(0)}s] ${JSON.stringify(s)}`);
    if (!chatSent && s?.parts?.length) {
        chatSent = true;
        await evalJs(`APP.conference._room.sendTextMessage(${JSON.stringify(chat)})`);
        console.log(`[browser] chat -> ${chat}`);
    }
}
chrome.kill();
await sleep(500);
rmSync(profile, { recursive: true, force: true });
process.exit(0);
