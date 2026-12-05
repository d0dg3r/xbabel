(async () => {
  const dbs = await indexedDB.databases();
  const name = dbs.map((d) => d.name).find((n) => n.startsWith("Teams:conversation-manager:"));
  const db = await new Promise((ok, ko) => {
    const r = indexedDB.open(name);
    r.onsuccess = () => ok(r.result);
    r.onerror = () => ko(r.error);
  });
  const rows = await new Promise((ok, ko) => {
    const r = db.transaction("conversations").objectStore("conversations").getAll();
    r.onsuccess = () => ok(r.result);
    r.onerror = () => ko(r.error);
  });
  db.close();
  return rows.map((c) => {
    const tp = c.threadProperties ?? {};
    const p = c.properties ?? {};
    return {
      id: c.id,
      threadType: tp.threadType ?? null,
      productThreadType: tp.productThreadType ?? null,
      hidden: p.hidden ?? tp.hidden ?? c.hidden ?? null,
      isOneOnOne: c.isOneOnOne ?? null,
      hasTopic: !!(tp.topic && String(tp.topic).trim()),
      hasShortTitle: !!(c.chatTitle?.shortTitle && String(c.chatTitle.shortTitle).trim()),
      members: Array.isArray(c.members) ? c.members.length : null,
      lastMessageType: c.lastMessage?.messageType ?? c.lastMessage?.messagetype ?? null,
      lastMessageTime: c.lastMessageTimeUtc ?? null,
    };
  });
})()
