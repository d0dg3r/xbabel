(() => {
  const items = [...document.querySelectorAll('[data-tid="chat-list-item"], [role="treeitem"]')];
  const ids = new Set();
  for (const el of items) {
    const id = el.getAttribute("data-item-key") || el.getAttribute("id") || el.getAttribute("data-tid") || "";
    ids.add(id);
  }
  return { renderedItems: items.length, distinctKeys: ids.size, sampleKeyShapes: [...ids].slice(0, 5).map((k) => k.replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, "<guid>").slice(0, 40)) };
})()
