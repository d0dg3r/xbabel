function xbabelCalendarScope(target) {
  const scopes = String(target || "")
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean);
  return scopes.some(
    (scope) =>
      scope === "calendars.read" ||
      scope === "calendars.read.all" ||
      scope === "calendars.read.shared" ||
      scope === "calendars.readbasic" ||
      scope === "calendars.readbasic.all" ||
      scope === "calendars.readbasic.shared" ||
      scope === "calendars.readwrite" ||
      scope === "calendars.readwrite.all" ||
      scope === "calendars.readwrite.shared" ||
      scope.endsWith("/calendars.read") ||
      scope.endsWith("/calendars.read.all") ||
      scope.endsWith("/calendars.read.shared") ||
      scope.endsWith("/calendars.readbasic") ||
      scope.endsWith("/calendars.readbasic.all") ||
      scope.endsWith("/calendars.readbasic.shared") ||
      scope.endsWith("/calendars.readwrite") ||
      scope.endsWith("/calendars.readwrite.all") ||
      scope.endsWith("/calendars.readwrite.shared")
  );
}

function xbabelReadGraphToken() {
  const isJwt = (value) =>
    typeof value === "string" &&
    /^eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$/.test(value);
  const marginMs = 60_000;
  const stillFresh = (expiresOn) => {
    const expires = Number(expiresOn) * 1000;
    return Number.isFinite(expires) && expires > Date.now() + marginMs;
  };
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
    const target = String(parsed.target || parsed.resource || "");
    if (!isJwt(secret)) continue;
    if (!stillFresh(parsed.expiresOn)) continue;
    const onGraph =
      lower.includes("graph.microsoft") || target.toLowerCase().includes("graph.microsoft");
    if (!onGraph || !xbabelCalendarScope(target)) continue;
    return secret;
  }
  return "";
}

async function xbabelAcquireGraphToken() {
  const cached = xbabelReadGraphToken();
  if (cached) return cached;

  const resource = "https://graph.microsoft.com";
  const entries = [];
  let activeHome = null;
  const take = (key, entry) => {
    if (key.endsWith("active-account-filters") && entry.homeAccountId) activeHome = entry.homeAccountId;
    if (typeof entry.secret === "string") entries.push(entry);
  };
  for (let index = 0; index < localStorage.length; index++) {
    const key = localStorage.key(index);
    let entry;
    try {
      entry = JSON.parse(localStorage.getItem(key));
    } catch (_) {
      continue;
    }
    if (!entry || typeof entry !== "object") continue;
    if (entry.id && entry.nonce && entry.data) continue;
    take(key, entry);
  }
  const ownAccount = (entry) => !activeHome || entry.homeAccountId === activeHome;
  const homeTenant = (entry) => (entry.homeAccountId || "").split(".")[1];
  const base = resource.replace(/\/+$/, "");

  const refreshTokens = entries
    .filter((entry) => entry.credentialType === "RefreshToken" && ownAccount(entry))
    .filter((entry) => !entry.expiresOn || Number(entry.expiresOn) * 1000 > Date.now())
    .sort(
      (first, second) => Number(second.lastUpdatedAt || 0) - Number(first.lastUpdatedAt || 0)
    );

  for (const refreshToken of refreshTokens) {
    const form = new URLSearchParams({
      client_id: refreshToken.clientId,
      grant_type: "refresh_token",
      refresh_token: refreshToken.secret,
      scope: base + "/Calendars.Read openid profile offline_access",
    });
    try {
      const response = await fetch(
        `https://login.microsoftonline.com/${homeTenant(refreshToken) || "organizations"}/oauth2/v2.0/token`,
        { method: "POST", body: form }
      );
      const answer = await response.json();
      if (!response.ok) continue;
      if (!xbabelCalendarScope(answer.scope || "")) continue;
      return answer.access_token;
    } catch (_) {
      continue;
    }
  }
  return "";
}
