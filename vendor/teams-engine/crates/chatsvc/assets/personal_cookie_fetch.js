// Personal Teams Free page-fetch on teams.live.com (ADR 0027).
// Acquires a SkypeToken via consumer authz inside the page (never returned to Rust),
// then calls chatsvc/CSA with X-Skypetoken. Cookies alone are not enough.
// args.binary (profile photos) answers {base64, contentType} instead of JSON.
try {
  // Both attempts share the download deadline. The authz request has its own timeout.
  const signal = args.timeoutMs ? AbortSignal.timeout(args.timeoutMs) : undefined;
  const cache = (window.__rustyTeamsPersonalSkype = window.__rustyTeamsPersonalSkype || {});
  const readTokenCache = __TOKEN_CACHE__;
  const unsealed = (window.__rustyTeamsUnsealed = window.__rustyTeamsUnsealed || new Map());
  let entries = [];
  const readEntries = async () => {
    entries = await readTokenCache(unsealed);
  };
  await readEntries();

  const activeHomeAccountId = () => {
    let activeHome = null;
    const homes = [];
    for (const [key, entry] of entries) {
      if (String(key).endsWith("active-account-filters") && entry.homeAccountId) {
        activeHome = entry.homeAccountId;
      }
      if (
        entry.credentialType === "AccessToken" &&
        entry.homeAccountId &&
        !homes.includes(entry.homeAccountId)
      ) {
        homes.push(entry.homeAccountId);
      }
    }
    if (activeHome) return { home: activeHome, ambiguous: false };
    if (homes.length > 1) return { home: null, ambiguous: true };
    return { home: homes.length === 1 ? homes[0] : null, ambiguous: false };
  };

  const findBearer = (pattern, now, identity) => {
    if (identity && identity.ambiguous) return null;
    const requiredHome = identity ? identity.home : null;
    let bearer = null;
    let bestExpires = 0;
    for (const [, entry] of entries) {
      if (
        entry.credentialType !== "AccessToken" ||
        (entry.tokenType && entry.tokenType !== "Bearer") ||
        typeof entry.secret !== "string" ||
        !entry.secret ||
        !pattern.test(entry.target || "")
      ) {
        continue;
      }
      if (requiredHome && entry.homeAccountId !== requiredHome) {
        continue;
      }
      const expires = Number(entry.expiresOn) * 1000;
      if (!Number.isFinite(expires) || expires <= now || expires <= bestExpires) {
        continue;
      }
      bearer = entry.secret;
      bestExpires = expires;
    }
    return bearer;
  };

  const BEARER_SCOPES = {
    "auth.fl": "https://auth.fl.teams.microsoft.com/teams.auth.readwrite",
    "mtsvc.fl": "https://mtsvc.fl.teams.microsoft.com/teams.mt.readwrite",
  };

  // Teams web renews a token only when it asks for something itself, which a hidden page may never
  // do. Then the page's own refresh token gets one, as MSAL would, kept in this page only.
  const renewBearer = async (service, identity) => {
    const now = Date.now();
    const refreshToken = entries
      .map(([, entry]) => entry)
      .filter(
        (entry) =>
          entry.credentialType === "RefreshToken" &&
          entry.homeAccountId === identity.home &&
          entry.secret &&
          (!entry.expiresOn || Number(entry.expiresOn) * 1000 > now),
      )
      .sort((first, second) => Number(second.lastUpdatedAt || 0) - Number(first.lastUpdatedAt || 0))[0];
    const tenant = (identity.home || "").split(".")[1];
    if (!refreshToken || !tenant) return null;
    const response = await fetch("https://login.microsoftonline.com/" + tenant + "/oauth2/v2.0/token", {
      method: "POST",
      body: new URLSearchParams({
        client_id: refreshToken.clientId,
        grant_type: "refresh_token",
        refresh_token: refreshToken.secret,
        scope: BEARER_SCOPES[service] + " openid profile offline_access",
      }),
      signal: AbortSignal.timeout(20000),
    });
    if (!response.ok) return null;
    const answer = await response.json();
    return answer.access_token
      ? { token: answer.access_token, until: now + Number(answer.expires_in || 0) * 1000 }
      : null;
  };

  const bearerFor = async (service, identity) => {
    const pattern = new RegExp(service.replace(".", "\\.") + "\\.teams\\.microsoft\\.com", "i");
    const stored = findBearer(pattern, Date.now(), identity);
    if (stored || !identity || identity.ambiguous || !identity.home) return stored;
    const renewals = (cache.renewals = cache.renewals || {});
    const key = service + "|" + identity.home;
    const known = renewals[key];
    if (!known || (!known.running && known.until <= Date.now() + 60000)) {
      const renewal = { running: true, token: null, until: 0 };
      renewals[key] = renewal;
      renewal.done = renewBearer(service, identity)
        .catch(() => null)
        .then((renewed) => {
          Object.assign(renewal, renewed || { until: Date.now() + 5 * 60000 }, { running: false });
        });
    }
    await renewals[key].done;
    return renewals[key].token;
  };

  // Bind cached tokens to the active MSAL homeAccountId so an account switch never reuses
  // another account's SkypeToken or bearer.
  const now = Date.now();
  const currentIdentity = activeHomeAccountId();
  if (currentIdentity.ambiguous) {
    return { status: 0, body: "ambiguous active account on the personal page" };
  }
  let skypeToken = cache.token;
  if (
    !cache.token ||
    cache.homeAccountId !== currentIdentity.home ||
    !cache.expires ||
    cache.expires <= now + 60000
  ) {
    const bearer = await bearerFor("auth.fl", currentIdentity);
    if (!bearer) {
      return { status: 0, body: "no auth.fl.teams access token on the personal page" };
    }
    let authz;
    try {
      authz = await fetch("https://teams.live.com/api/auth/v2.0/authz/consumer", {
        method: "POST",
        credentials: "include",
        headers: {
          Authorization: "Bearer " + bearer,
          "Content-Type": "application/json",
          "x-ms-client-type": "desktop",
          "x-ms-client-version": "27/24010100000",
        },
        body: "{}",
      });
    } catch (error) {
      return { status: 0, body: "authz_unreachable: " + String(error) };
    }
    if (!authz.ok) {
      return { status: authz.status, body: "authz_http_" + authz.status };
    }
    let answer;
    try {
      answer = await authz.json();
    } catch (error) {
      return { status: 0, body: "authz_shape" };
    }
    const skype = answer && answer.skypeToken && answer.skypeToken.skypetoken;
    if (typeof skype !== "string" || !skype) {
      return { status: 0, body: "authz_no_skypetoken" };
    }
    skypeToken = skype;
    // Only publish into the shared cache if this identity is still active, so a late
    // overlapping acquisition from a previous account cannot clobber the active token.
    await readEntries();
    const latest = activeHomeAccountId();
    if (!latest.ambiguous && latest.home === currentIdentity.home) {
      cache.token = skype;
      cache.homeAccountId = currentIdentity.home;
      cache.expires = now + Number((answer.skypeToken && answer.skypeToken.expiresIn) || 3600) * 1000;
    }
  }

  const headers = {
    ...(args.headers || {}),
  };
  if (args.authMode === "skype_token") {
    headers.Authorization = "skype_token " + skypeToken;
    if (!Object.keys(headers).some((name) => /^x-ms-client-version$/i.test(name))) {
      headers["x-ms-client-version"] = "1415/1.0.0.2018090100";
    }
  } else {
    headers["X-Skypetoken"] = skypeToken;
  }
  // JSON posts need Content-Type; skype_fetch_args does not always set it, and
  // middle-tier searchUsers answers 415 without it.
  if (
    args.body !== null &&
    args.body !== undefined &&
    !Object.keys(headers).some((name) => /^content-type$/i.test(name))
  ) {
    headers["Content-Type"] = "application/json";
  }
  // Middle-tier (/api/mt/…) needs the mtsvc MSAL access token from page storage.
  // Host and path only: a media address from a message may carry the words in its query.
  if (/^https:\/\/teams\.live\.com\/api\/mt\//i.test(args.url || "")) {
    const mtBearer = await bearerFor("mtsvc.fl", currentIdentity);
    if (!mtBearer) {
      return { status: 0, body: "no mtsvc.fl.teams access token on the personal page" };
    }
    headers.Authorization = "Bearer " + mtBearer;
  }
  const sameOrigin = /^https:\/\/teams\.live\.com\//i.test(args.url || "");
  const init = {
    method: args.method,
    credentials: sameOrigin ? "include" : "omit",
    headers,
  };
  if (signal) {
    init.signal = signal;
  }
  if (args.body !== null && args.body !== undefined) {
    init.body = typeof args.body === "string" ? args.body : JSON.stringify(args.body);
  }
  function stripPersonalSecrets(value) {
    if (Array.isArray(value)) {
      return value.map(stripPersonalSecrets);
    }
    if (!value || typeof value !== "object") {
      return value;
    }
    const out = {};
    for (const key of Object.keys(value)) {
      if (/^(password|skypeToken|skypetoken|cookie|access_token|secret)$/i.test(key)) {
        continue;
      }
      out[key] = stripPersonalSecrets(value[key]);
    }
    return out;
  }
  const response = await fetch(args.url, init);
  // Binary answers (profile photos) come back as {base64, contentType}, the shape the
  // session transport uses for binary_get. Only success bodies are read as bytes.
  if (args.binary && response.ok) {
    const maxBytes = args.maxBytes || 5 * 1024 * 1024;
    let bytes;
    if (args.maxBytes && response.body && typeof response.body.getReader === "function") {
      const length = Number(response.headers.get("Content-Length"));
      if (Number.isFinite(length) && length > maxBytes) {
        await response.body.cancel();
        return { status: 413, body: "file exceeds " + maxBytes + " byte limit" };
      }
      const reader = response.body.getReader();
      const chunks = [];
      let total = 0;
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;
        total += value.byteLength;
        if (total > maxBytes) {
          await reader.cancel();
          return { status: 413, body: "file exceeds " + maxBytes + " byte limit" };
        }
        chunks.push(value);
      }
      bytes = new Uint8Array(total);
      let offset = 0;
      for (const chunk of chunks) {
        bytes.set(chunk, offset);
        offset += chunk.byteLength;
      }
    } else {
      bytes = new Uint8Array(await response.arrayBuffer());
    }
    if (bytes.length > maxBytes) {
      return { status: 413, body: "download is " + bytes.length + " bytes, over the limit" };
    }
    let binary = "";
    for (let offset = 0; offset < bytes.length; offset += 0x8000) {
      binary += String.fromCharCode.apply(null, bytes.subarray(offset, offset + 0x8000));
    }
    return {
      status: response.status,
      retryAfter: response.headers.get("Retry-After"),
      body: { base64: btoa(binary), contentType: response.headers.get("Content-Type") },
    };
  }
  const text = await response.text();
  let body = text;
  try {
    body = text ? JSON.parse(text) : null;
  } catch (error) {}
  body = stripPersonalSecrets(body);
  return {
    status: response.status,
    retryAfter: response.headers.get("Retry-After"),
    body,
  };
} catch (error) {
  return { status: 0, body: String(error) };
}
