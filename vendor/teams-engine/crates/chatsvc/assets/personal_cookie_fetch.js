// Personal Teams Free page-fetch on teams.live.com (ADR 0027).
// Acquires a SkypeToken via consumer authz inside the page (never returned to Rust),
// then calls chatsvc/CSA with X-Skypetoken. Cookies alone are not enough.
// args.binary (profile photos) answers {base64, contentType} instead of JSON.
try {
  const cache = (window.__rustyTeamsPersonalSkype = window.__rustyTeamsPersonalSkype || {});
  const now = Date.now();
  if (!cache.token || !cache.expires || cache.expires <= now + 60000) {
    let bearer = null;
    for (let i = 0; i < localStorage.length; i++) {
      const key = localStorage.key(i);
      let entry;
      try {
        entry = JSON.parse(localStorage.getItem(key));
      } catch (error) {
        continue;
      }
      if (
        !entry ||
        entry.credentialType !== "AccessToken" ||
        (entry.tokenType && entry.tokenType !== "Bearer") ||
        typeof entry.secret !== "string" ||
        !entry.secret ||
        Number(entry.expiresOn) * 1000 <= now
      ) {
        continue;
      }
      if (!/auth\.fl\.teams\.microsoft\.com/i.test(entry.target || "")) {
        continue;
      }
      bearer = entry.secret;
      break;
    }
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
    cache.token = skype;
    cache.expires = now + Number((answer.skypeToken && answer.skypeToken.expiresIn) || 3600) * 1000;
  }

  const headers = {
    ...(args.headers || {}),
    "X-Skypetoken": cache.token,
  };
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
  if (/\/api\/mt\//i.test(args.url || "")) {
    let mtBearer = null;
    for (let i = 0; i < localStorage.length; i++) {
      const key = localStorage.key(i);
      let entry;
      try {
        entry = JSON.parse(localStorage.getItem(key));
      } catch (error) {
        continue;
      }
      if (
        !entry ||
        entry.credentialType !== "AccessToken" ||
        typeof entry.secret !== "string" ||
        !entry.secret ||
        Number(entry.expiresOn) * 1000 <= now
      ) {
        continue;
      }
      if (!/mtsvc\.fl\.teams\.microsoft\.com/i.test(entry.target || "")) {
        continue;
      }
      mtBearer = entry.secret;
      break;
    }
    if (!mtBearer) {
      return { status: 0, body: "no mtsvc.fl.teams access token on the personal page" };
    }
    headers.Authorization = "Bearer " + mtBearer;
  }
  const init = {
    method: args.method,
    credentials: "include",
    headers,
  };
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
    const maxBytes = 5 * 1024 * 1024;
    const bytes = new Uint8Array(await response.arrayBuffer());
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
