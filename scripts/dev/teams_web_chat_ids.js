// Read-only: scrolls the Teams web chat tree once and returns every chat id it rendered.
// Evaluated by scripts/dev/cdp_eval.py; the scroll position is restored at the end.
(async () => {
  const seen = new Map();
  const grab = () => document.querySelectorAll('[role="treeitem"]').forEach(e => {
    const type = e.getAttribute('data-item-type');
    const blob = (e.getAttribute('data-tabster') || '') + ' ' + (e.getAttribute('aria-labelledby') || '');
    const m = blob.match(/19:[^"\s]+?@[a-z0-9.]+/i);
    if (m && !seen.has(m[0])) seen.set(m[0], { type, title: e.innerText.split('\n')[0].slice(0, 60) });
  });
  const first = document.querySelector('[role="treeitem"]');
  let box = first && first.parentElement;
  while (box && !(box.scrollHeight > box.clientHeight + 5 && /auto|scroll/.test(getComputedStyle(box).overflowY))) box = box.parentElement;
  if (!box) { grab(); return { error: 'no scroll box', ids: [...seen] }; }
  const start = box.scrollTop;
  box.scrollTop = 0;
  let last = -1, rounds = 0;
  while (rounds < 400) {
    grab();
    await new Promise(r => setTimeout(r, 250));
    grab();
    if (box.scrollTop === last) {
      await new Promise(r => setTimeout(r, 1500)); grab();
      box.scrollTop += box.clientHeight * 0.8;
      await new Promise(r => setTimeout(r, 400));
      if (box.scrollTop === last) break;
    }
    last = box.scrollTop;
    box.scrollTop += box.clientHeight * 0.8;
    rounds++;
  }
  box.scrollTop = start;
  return { rounds, count: seen.size, items: [...seen].map(([id, v]) => ({ id, ...v })) };
})()
