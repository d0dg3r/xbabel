(async () => {
  const dbs = await indexedDB.databases();
  const out = [];
  for (const { name } of dbs) {
    if (!/conversation|chat/i.test(name)) continue;
    const db = await new Promise((ok, ko) => {
      const r = indexedDB.open(name);
      r.onsuccess = () => ok(r.result);
      r.onerror = () => ko(r.error);
    });
    const stores = [];
    for (const s of db.objectStoreNames) {
      const count = await new Promise((ok) => {
        const r = db.transaction(s).objectStore(s).count();
        r.onsuccess = () => ok(r.result);
        r.onerror = () => ok(-1);
      });
      stores.push(`${s}=${count}`);
    }
    db.close();
    out.push({ db: name.replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, "<id>"), stores });
  }
  return out;
})()
