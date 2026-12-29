// Finds the AI answer in a Google page by what a person sees, because Google's class names change all the time.
const Answer = (() => {
  const SUFFIX = ' (ответь кратко, 2-3 предложения простым текстом, для озвучки)';
  const TITLE = /^(обзор от ии|ai overview)$/i;
  const WAIT = /^(создание|создаётся|создается|генерация|выполняется|думаю|поиск|generating|searching|thinking)(?!\p{L}).{0,60}$/iu;
  const NONE = /(обзор от ии|ai overview).{0,40}(недоступ|not available)|не удалось создать обзор/i;
  const SKIP = 'script,style,noscript,svg,[role=navigation],[role=search],[role=tablist],nav,header,footer,form,textarea,input,select,[contenteditable=true],[aria-hidden=true],sup';

  const shown = e => { const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 1 && r.height > 1 && s.visibility !== 'hidden' && s.opacity !== '0'; };
  /** Is the element a word of a sentence: "о погоде, или ..."? A source label stands after the full stop. */
  const word = e => {
    let block = e.parentElement; while (block.parentElement && /^(inline|contents)/.test(getComputedStyle(block).display)) block = block.parentElement;
    const side = from => { const r = document.createRange(); r.selectNodeContents(block); from ? r.setStartAfter(e) : r.setEndBefore(e); return r.toString().trim(); };
    const before = side(false), after = side(true);
    return !!before && !/[.!?…]$/.test(before) && (/^[,.;:?!)]|^\p{Ll}/u.test(after) || /[,:—(]$/.test(before));
  };
  /** A source label: a small inline element with an icon in it, or "Википедия +1". */
  const chip = e => {
    const t = e.textContent.trim();
    return t.length < 60 && getComputedStyle(e).display.startsWith('inline') && (/\s\+\d+$/.test(t) || (!!e.querySelector('img,svg') && !word(e)));
  };

  /** Google makes names inside a sentence into buttons; those are text. A button on its own is a control. */
  const control = e => e.matches('button,[role=button]') && (!getComputedStyle(e).display.startsWith('inline')
    || ![...(e.closest('p,li,div:not([role=button])') ?? e.parentElement).childNodes].some(n => n !== e && !n.contains(e) && n.textContent.trim()));
  /** A card with a source: a list item with a picture, or one that is hardly more than a link to a site. */
  const source = e => e.matches('li') && ![...e.querySelectorAll('*')].some(x => +getComputedStyle(x).fontWeight >= 600 && /:$/.test(x.textContent.trim())) && (!!e.querySelector('img') || [...e.querySelectorAll('a[href^=http]')].some(a => a.textContent.trim().length > .6 * e.textContent.trim().length));

  /** Something to look at, not to read: a picture, a map, a chart. Icons are smaller. */
  const graphic = e => { const r = e.getBoundingClientRect(); return r.width >= 72 && r.height >= 48 && shown(e); };
  const prose = e => [e, ...e.querySelectorAll('p,li,div,span')].some(x => [...x.childNodes].filter(n => n.nodeType === 3).map(n => n.data.trim()).join(' ').length > 90);
  /** A box of its own: rounded, framed or with a background. */
  const boxed = e => { const s = getComputedStyle(e); return parseFloat(s.borderRadius) > 0 || parseFloat(s.borderTopWidth) > 0 && parseFloat(s.borderLeftWidth) > 0 || s.boxShadow !== 'none' || !/^(rgba\(0, 0, 0, 0\)|transparent)$/.test(s.backgroundColor) && s.backgroundColor !== getComputedStyle(document.body).backgroundColor; };
  /** What to look at inside the root: Map of element -> {kind: pic} a photo, {kind: place} a photo with a name beside it, {kind: card} the rest, shown as a picture of itself. */
  function cards(root) {
    const all = [...root.querySelectorAll('img,canvas,svg,video,iframe')].filter(graphic), out = new Map();
    for (const g of all) {
      let e = g, place = null, limit = 0;
      const photo = g.matches('img') && /^(data:image\/|https:\/\/)/.test(g.currentSrc || g.src);
      for (let p = g.parentElement; p && p !== root && root.contains(p); p = p.parentElement) {
        const r = p.getBoundingClientRect(), text = p.innerText?.trim() ?? '';
        if (photo && !limit) { if (r.height < 180 && text.length < 160 && !all.some(o => o !== g && p.contains(o)) && !p.matches('ul,ol')) { if (text) place = p; } else limit = 1; }
        if (prose(p) || text.length > 600 || r.height > 700) break;
        if (boxed(p)) e = p;
      }
      const alone = !all.some(o => o !== g && e.contains(o));
      if (place) out.set(place, { kind: 'place', g }); else if (photo && alone && !e.innerText?.trim()) out.set(g, { kind: 'pic', g }); else out.set(e, { kind: 'card' });
    }
    for (const e of [...out.keys()]) if ([...out.keys()].some(o => o !== e && o.contains(e))) out.delete(e);
    return out;
  }

  /** The answer in reading order: [{node, kind: card|place|pics|p|li|h|table|code, runs: [{t, b, a}], text}]. */
  function blocks(root) {
    const found = new Map(), out = [], pictures = cards(root), holds = e => [...pictures.keys()].some(p => e.contains(p));
    const outside = e => { const a = e.closest('a[href]'); return a && /^https?:$/.test(a.protocol) && !/(^|\.)google\.[a-z.]+$/.test(a.hostname) ? a.href : undefined; };
    (function walk(e, block) {
      const picture = pictures.get(e);
      if (picture) {
        const a = outside(e) ?? e.closest('a[href]')?.href ?? e.querySelector('a[href]')?.href, src = picture.g?.currentSrc || picture.g?.src, words = (e.innerText ?? '').trim();
        if (picture.kind === 'pic') { const one = { src, alt: e.alt ?? '', a }, last = out.at(-1); last?.kind === 'pics' ? last.pics.push(one) : out.push({ node: e, kind: 'pics', pics: [one], text: '' }); }
        else if (picture.kind === 'place') { const lines = [], w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT); while (w.nextNode()) { const x = w.currentNode.data.trim(); if (/[\p{L}\d]/u.test(x) && w.currentNode.parentElement.getClientRects().length) lines.push(x); } out.push({ node: e, kind: 'place', pic: { src, alt: lines[0] }, lines, a, text: lines.join(', ') }); }
        else { const r = e.getBoundingClientRect(); out.push({ node: e, kind: 'card', text: words.replace(/\s+/g, ' ') || 'Картинка', a, x: r.x + scrollX, y: r.y + scrollY, w: r.width, h: r.height }); }
        return;
      }
      if (e.matches('ul[role=listbox],[role=dialog]') || source(e) || !holds(e) && (e.matches(SKIP) || !shown(e) && getComputedStyle(e).display !== 'contents' || chip(e) || control(e))) return;
      if (e.matches('table')) { out.push({ node: e, kind: 'table', rows: [...e.rows].map(r => [...r.cells].map(c => c.innerText.replace(/\s+/g, ' ').trim())) }); return; }
      if (e.matches('pre')) { out.push({ node: e, kind: 'code', text: e.innerText.trimEnd() }); return; }
      const style = getComputedStyle(e);
      if (!/^(inline|contents)/.test(style.display)) block = e;
      for (const c of e.childNodes) {
        if (c.nodeType === 1) walk(c, block);
        else if (c.nodeType === 3 && (c.data.trim() || found.has(block))) {
          if (!found.has(block)) { const b = { node: block, runs: [] }; found.set(block, b); out.push(b); }
          found.get(block).runs.push({ t: c.data.trim() ? c.data.replace(/\s+/g, ' ') : ' ', b: +style.fontWeight >= 600 || undefined, a: outside(e) });
        }
      }
    })(root, root);
    for (const b of out) {
      if (b.rows) { b.text = b.rows.map(r => r.join(' ')).join('\n'); continue; }
      if (b.kind) continue;
      b.runs.forEach((r, i) => { const p = b.runs[i - 1]; if (!p || / $/.test(p.t) || !p.t) r.t = r.t.trimStart(); if (p && /^ ?[.,;:!?)]/.test(r.t)) { p.t = p.t.trimEnd(); r.t = r.t.trimStart(); } });
      b.runs = b.runs.filter(r => r.t); if (b.runs.length) b.runs.at(-1).t = b.runs.at(-1).t.trimEnd();
      b.text = b.runs.map(r => r.t).join('');
      const li = b.node.closest('li'), h = b.node.closest('h1,h2,h3,h4,[role=heading]');
      b.kind = h ? 'h' : li ? 'li' : 'p';
      if (li) { let up = li.parentElement; b.depth = 0; while ((up = up?.closest('li')) && root.contains(up)) { b.depth++; up = up.parentElement; } if (li.parentElement?.matches('ol')) b.n = [...li.parentElement.children].indexOf(li) + 1; }
    }
    return out.filter(b => ['card', 'pics', 'place'].includes(b.kind) || /[\p{L}\d]/u.test(b.text));
  }

  /** The box with the overview: goes up from its title until there is an answer inside. */
  function overview(doc = document) {
    const title = [...doc.querySelectorAll('h1,h2,h3,[role=heading],strong,span,div')]
      .find(e => e.childElementCount < 3 && TITLE.test(e.textContent.trim()) && shown(e));
    if (!title) return null;
    for (let e = title.parentElement; e && e !== doc.body; e = e.parentElement) {
      if (e.querySelector('#search,#rso')) return null;
      if (blocks(e).some(b => b.text.length > 25 && !TITLE.test(b.text) && !WAIT.test(b.text))) return e;
    }
    return null;
  }

  /** The answer as it is shown: what follows the question, without titles and service lines. */
  function clean(list, { query = '' } = {}) {
    const q = query.replace(SUFFIX, '').replace(/\s+/g, ' ').trim().toLowerCase(), own = x => { const l = x.toLowerCase(); return l === q || l.replace(SUFFIX.trim(), '').trim() === q; };
    const last = q ? list.findLastIndex(b => own(b.text)) : -1;
    return list.slice(last + 1).filter(({ text }) => !text || !TITLE.test(text) && !WAIT.test(text));
  }

  /** What to say out loud: short, without titles, the question itself and "ask me more" at the end. */
  function speech(list, { query = '', limit = 450 } = {}) {
    const q = query.replace(SUFFIX, '').trim().toLowerCase();
    const out = [];
    let size = 0;
    for (const { text, kind } of list) {
      if (kind === 'table' || kind === 'code' || kind === 'card' || kind === 'pics') continue;
      const low = text.toLowerCase();
      if (TITLE.test(text) || WAIT.test(text) || low === q || low.includes(SUFFIX.trim()) || /^подробнее(?!\p{L}).*(стать|сайт|ссылк)/iu.test(text)) continue;
      if (/\?$/.test(text)) continue;
      if (out.length && size + text.length > limit) break;
      out.push(/[.!?:;…]$/.test(text) ? text : text + '.');
      size += text.length;
    }
    return out.join(' ').replace(/км²/g, 'квадратных километров');
  }

  const titled = () => [...document.querySelectorAll('h1,h2,h3,[role=heading],strong,span,div')].some(e => e.childElementCount < 3 && TITLE.test(e.textContent.trim()));

  return { SUFFIX, NONE, titled, clean, blocks, overview, speech };
})();
if (typeof module !== 'undefined') module.exports = Answer;
