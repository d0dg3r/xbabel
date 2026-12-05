(() => {
  const keys = Object.keys(localStorage);
  const accountKeys = keys.filter((k) => /msal\.account\.keys|login\.windows\.net|login\.microsoftonline/.test(k));
  const raw = localStorage.getItem(keys.find((k) => k.startsWith("msal.account.keys")) ?? "") ?? "";
  let parsed = null;
  try {
    parsed = JSON.parse(raw);
  } catch {}
  return {
    totalKeys: keys.length,
    accountKeyCount: accountKeys.length,
    accountKeysListType: Array.isArray(parsed) ? `array(${parsed.length})` : typeof parsed,
    accountKeyShape: Array.isArray(parsed)
      ? parsed.map((k) => k.replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, "<guid>"))
      : null,
  };
})()
