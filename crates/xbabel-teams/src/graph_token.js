function xbabelReadGraphToken() {
  const isJwt = (value) =>
    typeof value === "string" &&
    /^eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$/.test(value);
  const storage = localStorage || {};
  for (const key of Object.keys(storage)) {
    const lower = key.toLowerCase();
    if (!lower.includes("accesstoken") && !lower.includes("access_token")) continue;
    const raw = storage.getItem(key);
    if (!raw) continue;
    let parsed;
    try {
      parsed = JSON.parse(raw);
    } catch (_) {
      continue;
    }
    const secret = parsed.secret || parsed.accessToken || parsed.access_token;
    const target = String(parsed.target || parsed.resource || "").toLowerCase();
    if (!isJwt(secret)) continue;
    if (lower.includes("graph.microsoft") || target.includes("graph.microsoft")) return secret;
  }
  return "";
}
