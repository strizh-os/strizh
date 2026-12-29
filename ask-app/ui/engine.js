// Runs in Google's page, under the chat. Asks what the person asked and passes the answer up.
(() => {
  if (window.top !== window) return;
  const params = new URLSearchParams(location.search), google = /(^|\.)google\.[a-z.]+$/.test(location.hostname);
  const kind = location.protocol === 'chrome-error:' ? 'error' : !google ? 'blank' : location.pathname !== '/search' ? 'person' : params.get('udm') === '50' ? 'ai' : 'search';
  const tell = m => window.ipc.postMessage(JSON.stringify(m)), sleep = ms => new Promise(r => setTimeout(r, ms));
  const go = (q, ai) => { location.href = 'https://www.google.com/search?' + new URLSearchParams({ q, hl: 'ru', ...(ai && { udm: '50' }) }); };
  let run = 0, before = new WeakSet(), followed = false;

  const root = () => kind === 'ai' || followed ? document.querySelector('[role=main],main,#main') ?? document.body : Answer.overview();
  const read = query => { const r = root(); return r ? Answer.clean(Answer.blocks(r).filter(b => !before.has(b.node)), { query }) : []; };

  async function watch(query, voice) {
    const me = ++run, start = Date.now(); let last = '', since = start, told = '';
    for (; me === run; await sleep(250)) {
      const list = read(query), text = list.map(b => b.text + (b.pics?.length ?? '')).join('\n'), now = Date.now();
      const pack = () => list.map(({ node, ...b }) => b);
      if (text.length > 1 && text !== last) { last = text; since = now; tell({ answer: pack() }); }
      // Google sometimes stops for a few seconds in the middle: what comes later is still added.
      else if (last && told !== last && now - since > 4000) { told = last; tell({ answer: pack(), done: true, speech: Answer.speech(list, { query, limit: 900 }) }); }
      else if (last && now - since > 25000) return;
      if (last) continue;
      const none = Answer.NONE.test(document.body?.innerText ?? '') || (now - start > 4000 && !Answer.titled());
      // Google gave a plain search instead of its AI page: read the overview there, and ask for the AI page once more.
      if (kind === 'search' && !followed && (none || now - start > 20000) && sessionStorage.again !== query) { sessionStorage.again = query; return go(query + (voice ? Answer.SUFFIX : ''), true); }
      if (now - start > 40000) return tell({ failed: true });
    }
  }

  window.__engine = m => {
    if (m.stop) { run++; return; }
    if (m.watch) return void watch(params.get('q') ?? m.watch, m.voice);
    // Google's own field keeps the thread of the conversation. Without it the previous question goes along in words.
    const field = m.follow && !m.fresh && google && [...document.querySelectorAll('textarea')].find(t => t.name !== 'q' && !t.closest('form[role=search],form[action="/search"]') && t.getClientRects().length);
    if (!field) return go(m.follow ? `${m.ask} (продолжение разговора, до этого я спрашивал: «${m.follow}»)` : m.ask, true);
    const r = root(); if (r) for (const b of Answer.blocks(r)) before.add(b.node);
    followed = true; field.focus();
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set.call(field, m.ask);
    field.dispatchEvent(new Event('input', { bubbles: true }));
    setTimeout(() => { for (const type of ['keydown', 'keypress', 'keyup']) field.dispatchEvent(new KeyboardEvent(type, { key: 'Enter', code: 'Enter', keyCode: 13, which: 13, bubbles: true, cancelable: true })); }, 150);
    watch(m.ask, m.voice);
  };
  addEventListener('keydown', e => { if (e.key === 'Escape') tell({ escape: true }); }, true);
  addEventListener('click', e => { const a = e.target.closest?.('a[href]'); if (a && google && /^https?:$/.test(a.protocol) && !/(^|\.)google\.[a-z.]+$/.test(a.hostname)) { e.preventDefault(); e.stopPropagation(); tell({ link: a.href }); } }, true);
  const begin = () => tell({ page: kind, q: kind === 'person' ? undefined : params.get('q') ?? undefined });
  document.readyState === 'loading' ? addEventListener('DOMContentLoaded', begin) : begin();
})();
