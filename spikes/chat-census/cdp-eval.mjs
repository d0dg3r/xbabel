// DEBUG throwaway: evaluate an expression in a Teams stage page over CDP and print the JSON result.
// Usage: node cdp-eval.mjs <port> <file-with-expression.js>
import { readFileSync } from "node:fs";

const [port, file] = process.argv.slice(2);
const expression = readFileSync(file, "utf8");

const res = await fetch(`http://127.0.0.1:${port}/json/list`);
const targets = await res.json();
const page = targets.find((t) => t.type === "page" && t.url.startsWith("https://teams."));
if (!page) {
  console.error("no Teams page on port", port);
  process.exit(2);
}

const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
  ws.onopen = resolve;
  ws.onerror = reject;
});
ws.send(
  JSON.stringify({
    id: 1,
    method: "Runtime.evaluate",
    params: { expression, awaitPromise: true, returnByValue: true, timeout: 60000 },
  }),
);
const reply = await new Promise((resolve) => {
  ws.onmessage = (event) => {
    const msg = JSON.parse(event.data);
    if (msg.id === 1) resolve(msg);
  };
});
ws.close();
if (reply.result?.exceptionDetails) {
  console.error(JSON.stringify(reply.result.exceptionDetails.exception?.description ?? reply.result.exceptionDetails));
  process.exit(1);
}
console.log(JSON.stringify(reply.result?.result?.value, null, 1));
