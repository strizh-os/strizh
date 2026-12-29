// The chat. Never reloads; the answers come from the engine through the program.
const $ = id => document.getElementById(id), send = m => window.ipc.postMessage(typeof m === 'string' ? m : 'engine:' + JSON.stringify(m));
const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text !== undefined) e.textContent = text; return e; };
const icon = (glyph, title, run) => { const b = el('button', 'i', glyph); b.type = 'button'; b.title = title; b.onclick = run; return b; };
const store = (k, v) => v === undefined ? JSON.parse(localStorage.getItem(k) ?? 'null') : localStorage.setItem(k, JSON.stringify(v));
let late = null, chats = store('chats') ?? [], chat = null, live = null, engineIn = null, voice = store('voice') ?? false, pinned = store('pinned') ?? false, big = store('big') ?? false;
const save = () => { chats.slice(100).forEach(c => forget(c)); chats = chats.slice(0, 100); store('chats', chats); look(); };

/* Pictures of Google's cards. Kept apart from the talk: they are big, and the talk is read whole at each start. */
const db = new Promise(r => { const q = indexedDB.open('cards', 1); q.onupgradeneeded = () => q.result.createObjectStore('cards'); q.onsuccess = () => r(q.result); q.onerror = () => r(null); });
const cards = async (mode, run) => { const d = await db; return d && new Promise(r => { const q = run(d.transaction('cards', mode).objectStore('cards')); q.onsuccess = () => r(q.result); q.onerror = () => r(null); }); };
const photos = b => [...(b.pics ?? []), ...(b.pic ? [b.pic] : [])];
const forget = c => { for (const m of c.messages) for (const b of m.blocks ?? []) for (const x of [b, ...photos(b)]) if (x.id) cards('readwrite', s => s.delete(x.id)); };
/* Google sends small photos inside the page itself; those go to the store too. */
const keep = blocks => blocks.flatMap(photos).forEach((p, i) => { if (p.src?.startsWith('data:')) { p.id = `${Date.now()}-p${i}`; const src = p.src; cards('readwrite', s => s.put(src, p.id)); seen.set(p.id, src); delete p.src; } });
const seen = new Map();
function photo(p) { const i = el('img'); i.alt = p.alt ?? ''; i.onerror = () => i.closest('a')?.remove(); const src = p.src ?? seen.get(p.id); if (src) i.src = src; else cards('readonly', s => s.get(p.id)).then(d => d ? i.src = d : i.onerror()); return i; }
const link = (a, q, more) => a && /^https?:/.test(a) ? a : 'https://www.google.com/search?' + new URLSearchParams({ q, hl: 'ru', ...more });
async function cardView(b, box) { const data = b.id && await cards('readonly', s => s.get(b.id)); if (!data) return; const i = el('img'); i.src = 'data:image/jpeg;base64,' + data; i.alt = b.text; i.style.width = b.w + 'px'; box.replaceChildren(i); }
window.__shot = (id, data) => { if (!/^[A-Za-z0-9+/=]+$/.test(data)) return; cards('readwrite', s => s.put(data, id)).then(() => { for (const c of document.querySelectorAll('.card')) if (c.dataset.id === id) cardView(c.block, c); }); };

const question = () => chat.messages.findLast(m => m.role === 'me').text;
function text(node, blocks) {
  const before = node.isConnected && node.dataset.count !== undefined ? +node.dataset.count : blocks.length; node.dataset.count = blocks.length;
  node.replaceChildren(...blocks.map(b => {
    if (b.kind === 'pics') { const row = el('div', 'pics'); for (const p of b.pics) { const a = el('a'); a.href = link(p.a, p.alt || question(), { udm: '2' }); a.title = p.alt ?? ''; a.append(photo(p)); row.append(a); } return row; }
    if (b.kind === 'place') { const a = el('a', 'place'), w = el('span'); a.href = link(b.a, b.lines[0]); w.append(el('b', '', b.lines[0]), el('small', '', b.lines.slice(1).join(' · '))); a.append(photo(b.pic), w); return a; }
    if (b.kind === 'card') { const c = el('a', 'card'); c.href = link(b.a, question()); c.title = 'Открыть в браузере'; c.block = b; c.dataset.id = b.id ?? ''; c.append(el('span', 'dim', b.text.slice(0, 120))); cardView(b, c); return c; }
    if (b.kind === 'table') { const t = el('table'); for (const r of b.rows) { const tr = t.insertRow(); for (const c of r) tr.insertCell().textContent = c; } return t; }
    if (b.kind === 'code') return el('pre', '', b.text);
    const box = el(b.kind === 'h' ? 'h3' : b.kind === 'li' ? 'span' : 'p');
    for (const r of b.runs) {
      let e = r.b && b.kind !== 'h' ? el('b', '', r.t) : document.createTextNode(r.t);
      if (r.a && /^https?:\/\//.test(r.a)) { const a = el('a'); a.href = r.a; a.append(e); e = a; }
      box.append(e);
    }
    if (b.kind !== 'li') return box;
    const li = el('div', 'li'); li.style.marginLeft = (b.depth ?? 0) * 20 + 'px'; li.append(el('i', '', b.n ? b.n + '.' : '•'), box); return li;
  }));
  if (live) return type(node);
  // Only what has just come moves.
  [...node.children].slice(before).forEach((e, i) => { e.classList.add('fresh'); e.style.animationDelay = Math.min(i, 6) * 40 + 'ms'; });
}
/* The words appear one after another, as they are read. Google sends whole pieces: the more is waiting, the faster they come, so this is never more than about a second behind. */
const still = matchMedia('(prefers-reduced-motion:reduce)'); let typing = 0;
function type(node) {
  clearInterval(typing); node.style.animation = 'none'; if (still.matches) return;
  const parts = [...node.children].map(e => { const t = []; if (!e.matches('.pics,.card,.place')) { const w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT); while (w.nextNode()) t.push([w.currentNode, w.currentNode.data]); } return { e, t, n: t.reduce((a, x) => a + x[1].length, 0) || 1 }; });
  const all = parts.reduce((a, p) => a + p.n, 0); let shown = Math.min(+node.dataset.typed || 0, all), first = true;
  const put = () => { let left = shown; for (const p of parts) {
    if (p.over) { left -= p.n; continue; }
    p.e.hidden = left <= 0; if (left <= 0) { if (!first) break; continue; }
    let l = left; for (const [x, full] of p.t) { const now = full.slice(0, Math.max(0, l)); if (x.data !== now) x.data = now; l -= full.length; }
    if (left >= p.n) { p.over = true; if (!first && !p.t.length) p.e.classList.add('fresh'); } left -= p.n; } first = false; node.dataset.typed = shown; };
  put(); if (shown >= all) return; node.setAttribute('aria-busy', true);
  typing = setInterval(() => { shown = Math.min(all, shown + Math.max(3, Math.ceil((all - shown) / 22))); put(); if (shown >= all || !node.isConnected) { clearInterval(typing); node.removeAttribute('aria-busy'); } }, 33);
}
const plain = blocks => blocks.filter(b => b.kind !== 'pics' && b.kind !== 'card').map(b => b.kind === 'li' ? `${'  '.repeat(b.depth ?? 0)}${b.n ? b.n + '.' : '•'} ${b.text}` : b.text).join('\n');

function answerView(m, i) {
  const box = el('div', 'ai'), t = el('div', 'text'); box.append(t);
  if (m.blocks?.length) text(t, m.blocks); else if (m === live?.message) (t.dataset.count = 0, t.append(el('span', 'wait'))); else t.append(el('p', '', m.error ?? 'Ответ остановлен.'));
  if (m !== live?.message) {
    const acts = el('div', 'acts');
    if (m.blocks?.length) {
      const copy = icon('\uE8C8', 'Скопировать', () => { navigator.clipboard.writeText(plain(m.blocks)); copy.textContent = '\uE73E'; setTimeout(() => copy.textContent = '\uE8C8', 1200); });
      acts.append(copy, icon('\uE767', 'Прочитать вслух', () => speechSynthesis.speaking ? hush() : say(m.speech ?? plain(m.blocks))));
    }
    if (i === chat.messages.length - 1) acts.append(icon('\uE72C', 'Спросить ещё раз', () => { if (offline()) return; chat.messages.pop(); const q = chat.messages.pop().text; ask(q); }));
    acts.append(icon('\uE774', 'Открыть в Google', () => send('open:https://www.google.com/search?' + new URLSearchParams({ q: chat.messages[i - 1].text, hl: 'ru' }))));
    box.append(acts);
  }
  return box;
}
function hello() {
  const tips = el('div', 'tips');
  for (const t of ['Рецепт домашних пельменей', 'Как убрать пятно от кофе', 'Чем заняться в выходные с детьми', 'Объясни простыми словами, что такое инфляция']) { const b = el('button', '', t); b.onclick = () => ask(t); tips.append(b); }
  return [el('div', 'hi', 'Чем помочь?'), tips];
}
function draw(keep) {
  const log = $('log'), top = log.scrollTop; $('name').textContent = chat?.title ?? 'Спросить'; log.classList.toggle('empty', !chat);
  if (!chat) {
    log.replaceChildren(...hello());
  } else {
    log.replaceChildren(...chat.messages.map((m, i) => { if (m.role === 'ai') return answerView(m, i); const r = el('div', 'me'); r.append(el('div', '', m.text)); return r; }));
    log.scrollTop = keep ? top : log.scrollHeight;
  }
  list(); state();
}
function list() {
  let day = ''; const out = [];
  for (const c of chats) {
    const d = Math.floor((new Date().setHours(24, 0, 0, 0) - c.at) / 864e5), name = d < 1 ? 'Сегодня' : d < 2 ? 'Вчера' : d < 7 ? 'На этой неделе' : 'Раньше';
    if (name !== day) out.push(el('div', 'day', day = name));
    const row = el('div', 'chat' + (c === chat ? ' now' : '')), open = el('button', '', c.title); open.title = c.title;
    open.onclick = () => { stop(); chat = c; if (innerWidth < 900) document.body.classList.remove('side'); draw(); $('text').focus(); };
    row.append(open, icon('\uE74D', 'Удалить чат', () => { if (c === chat) { stop(); chat = null; } forget(c); chats = chats.filter(x => x !== c); save(); draw(); })); out.push(row);
  }
  $('list').replaceChildren(...(out.length ? out : [el('div', 'day', 'Здесь будут ваши чаты')]));
}
function state() { $('send').textContent = live ? '\uE71A' : '\uE74A'; $('send').title = live ? 'Остановить' : 'Отправить (Enter)'; $('send').disabled = !live && !$('text').value.trim(); $('voice').classList.toggle('on', voice); $('pin').classList.toggle('on', pinned); document.body.classList.contains('page') && ($('name').textContent = 'Google просит подтвердить, что вы человек'); }

/* No internet: say it at once and keep the question. */
const LOST = 'Нет связи с Google. Проверьте интернет и спросите ещё раз.';
let clock = 0;
const waitFor = ms => { clearTimeout(clock); clock = setTimeout(() => live && !live.message.blocks.length && lost(), ms); };
function lost() { if (!live) return; send('reset'); engineIn = null; warmed = false; page(false); finish(LOST); }
function net() { $('net').hidden = navigator.onLine; state(); if (!navigator.onLine) lost(); }
function offline() { if (navigator.onLine) return false; const n = $('net'); n.hidden = false; n.classList.remove('look'); void n.offsetWidth; n.classList.add('look'); return true; }

function ask(q) {
  if (offline()) { if (!field.value) { field.value = q; grow(); } return; }
  hush(); stop();
  if (!chat) { chat = { id: Date.now(), title: q.slice(0, 60), messages: [] }; chats.unshift(chat); }
  chat.at = Date.now(); chats.sort((a, b) => b.at - a.at);
  const past = chat.messages.findLast(m => m.role === 'me')?.text, message = { role: 'ai', blocks: [] };
  chat.messages.push({ role: 'me', text: q }, message); live = { message, q };
  // The engine still holds this conversation only if the last question went through it.
  send({ ask: q, voice, follow: past, fresh: engineIn !== chat.id }); engineIn = chat.id; waitFor(20000); save(); draw(); $('log').querySelector('.me:nth-last-child(2)')?.classList.add('fresh');
}
function stop() { late = null; if (!live) return; send({ stop: true }); live = null; page(false); save(); }
function finish(error) { if (!live) return; if (error) live.message.error = error; live = null; save(); draw(true); }
function page(on) { if (document.body.classList.contains('page') === on) return; document.body.classList.toggle('page', on); send(on ? 'page:1' : 'page:0'); if (!on) $('name').textContent = chat?.title ?? 'Спросить'; state(); }

/* From the engine */
window.__ui = raw => {
  const m = JSON.parse(raw);
  if (m.escape) return send('hide');
  if (m.link) return send('open:' + m.link);
  if (m.page === 'error') return lost();
  if (m.page) { if (!live || (m.q !== undefined && !m.q.startsWith(live.q))) return; late = null; if (m.page === 'person') { clearTimeout(clock); return page(true); } page(false); if (m.page !== 'blank') waitFor(50000); if (m.page !== 'blank') send({ watch: live.q, voice }); return; }
  if (!live && late && m.done && chat?.messages.at(-1) === late) { forget({ messages: [late] }); live = { message: late }; m.speech = ''; }
  if (!live) return;
  if (m.failed) return finish('Google не дал ответа. Попробуйте спросить иначе или откройте поиск.');
  if (!m.answer) return;
  live.message.blocks = m.answer;
  if (m.done) m.answer.filter(b => b.kind === 'card').slice(0, 12).forEach((b, i) => { b.id = `${Date.now()}-${i}`; send('shot:' + JSON.stringify({ id: b.id, x: b.x, y: b.y, w: Math.min(b.w, 1200), h: Math.min(b.h, 1200) })); });
  if (m.done) keep(m.answer);
  if (m.done) { late = live.message; live.message.speech = m.speech; const say_ = m.speech; finish(); if (voice && say_) say(say_); return; }
  text($('log').lastElementChild.querySelector('.text'), m.answer);
};
/* From the program */
window.__shown = () => { document.body.classList.remove('shown'); void document.body.offsetWidth; document.body.classList.add('shown'); $('text').focus(); };
window.__hidden = () => hush();
/* What the person typed while the program was still opening: a question that was sent, and what is in the field. */
window.__begin = (q, draft) => { field.focus(); if (innerWidth < 900) document.body.classList.remove('side'); if (q) { chat = null; ask(q); } if (draft) { field.value = draft; grow(); warm(); } };

const hush = () => speechSynthesis.cancel();
function say(t) { hush(); const u = new SpeechSynthesisUtterance(t), ru = speechSynthesis.getVoices().filter(v => /^ru/i.test(v.lang)); u.lang = 'ru-RU'; u.voice = ru.find(v => /natural/i.test(v.name)) ?? ru[0] ?? null; u.rate = 1.1;
  const mute = $('mute'); u.onstart = () => mute.hidden = true; u.onerror = e => { if (/interrupted|canceled/.test(e.error)) return; mute.hidden = false; clearTimeout(mute.clock); mute.clock = setTimeout(() => mute.hidden = true, 9000); };
  speechSynthesis.speak(u); }
speechSynthesis.getVoices();   // the list comes a second later: asked for now, it is there by the first answer

const field = $('text'), grow = () => { field.style.height = 'auto'; field.style.height = Math.min(field.scrollHeight, 160) + 'px'; state(); };
const submit = () => { if (live) return stop(), draw(true); const q = field.value.trim(); if (q && !offline()) { field.value = ''; grow(); ask(q); } };
const fresh = () => { stop(); chat = null; draw(); field.focus(); };
let warmed = false; const warm = () => { if (!warmed && field.value.trim() && navigator.onLine) { warmed = true; send('warm'); } };
field.oninput = () => { grow(); warm(); }; field.onkeydown = e => { if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); if (!live) submit(); } };
$('form').onsubmit = e => { e.preventDefault(); submit(); };
$('mic').onclick = () => { field.focus(); send('mic'); };
$('menu').onclick = () => document.body.classList.toggle('side'); $('new').onclick = fresh;
$('voice').onclick = () => { store('voice', voice = !voice); if (!voice) hush(); state(); look(); };
$('pin').onclick = () => { store('pinned', pinned = !pinned); send('pin:' + +pinned); state(); look(); };
$('size').onclick = () => { store('big', big = !big); send('big:' + +big); document.body.classList.toggle('side', big); look(); };
$('netset').onclick = () => send('network'); addEventListener('online', net); addEventListener('offline', net);
$('close').onclick = () => send('hide'); $('name').onmousedown = e => { if (e.button === 0) send('drag'); };
addEventListener('keydown', e => { if (e.key === 'Escape') { if (live) { stop(); draw(true); } else send('hide'); } if (e.ctrlKey && e.code === 'KeyN') { e.preventDefault(); fresh(); } });
addEventListener('click', e => { const a = e.target.closest('a[href]'); if (a) { e.preventDefault(); send('open:' + a.href); } });

/* What the window looks like when it opens: src/cover.rs draws this until the page is there, so that nothing moves when it comes.
   Measured on the page itself: a new button needs nothing there. */
const paint = c => { const [r, g, b, a = 1] = c.match(/[\d.]+/g).map(Number); return a ? [r, g, b, Math.round(a * 255)] : null; };
function lines(node) {
  const out = [], r = document.createRange(), t = node.data;
  for (let i = 0; i < t.length; i++) { r.setStart(node, i); r.setEnd(node, i + 1); const b = r.getClientRects()[0]; if (!b) continue; const l = out.at(-1); if (l && Math.abs(l.y - b.top) < 3) { l.t += t[i]; l.r = b.right; } else out.push({ t: t[i], x: b.left, y: b.top, r: b.right, h: b.height }); }
  return out.filter(l => l.t.trim());
}
function measure() {
  const items = [], walk = (e, part) => {
    const c = getComputedStyle(e), b = e.getBoundingClientRect(); if (c.display === 'none' || c.visibility === 'hidden' || c.opacity === '0' || b.top > innerHeight) return;
    part = e.tagName === 'HEADER' ? 'top' : e.id === 'name' ? 'name' : e.id === 'list' ? 'side' : e.id === 'log' ? 'mid' : e.className === 'low' ? 'low' : part;
    const fill = paint(c.backgroundColor), all = parseFloat(c.borderLeftWidth) > 0, line = all || parseFloat(c.borderRightWidth) > 0 ? paint(e.id === 'form' ? 'rgba(255,255,255,.22)' : c.borderRightColor) : null;
    if (fill || line) items.push({ at: [b.left, b.top, b.width, b.height], part, fill, line, all, radius: c.borderRadius.endsWith('%') ? b.width / 2 : parseFloat(c.borderRadius) || 0 });
    if (e.id === 'text') return;
    for (const n of e.childNodes) if (n.nodeType === 1) walk(n, part); else if (n.nodeType === 3 && n.data.trim()) for (const l of lines(n))
      items.push({ at: [l.x, l.y, Math.min(l.r, b.right) - l.x, l.h], part, text: l.t, color: paint(c.color), font: c.fontFamily.split(',')[0].replace(/"/g, ''), size: parseFloat(c.fontSize), weight: +c.fontWeight, cut: l.r > b.right + 1 });
  };
  walk(document.body, 'back'); const f = field.getBoundingClientRect();
  return { wide: innerWidth, high: innerHeight, big, field: [f.left, f.top, f.width, f.height], items };
}
function look() { clearTimeout(look.clock); look.clock = setTimeout(() => {
  if (live || field.value || document.body.classList.contains('page') || !innerWidth) return;
  // The window opens without a talk. That is put up, measured and taken away again before anybody can see it.
  const log = $('log'), kept = [...log.childNodes], top = log.scrollTop, was = chat, body = document.body, name = body.className, notes = [$('net'), $('mute')], off = notes.map(n => n.hidden), still = el('style', '', '*{transition:none!important;animation:none!important}');
  document.head.append(still); body.classList.toggle('side', big && innerWidth >= 900); notes.forEach(n => n.hidden = true); chat = null; log.classList.add('empty'); log.replaceChildren(...hello()); $('name').textContent = 'Спросить'; list();
  let seen; try { seen = measure(); } finally { chat = was; log.classList.toggle('empty', !chat); log.replaceChildren(...kept); log.scrollTop = top; $('name').textContent = chat?.title ?? 'Спросить'; list(); body.className = name; notes.forEach((n, i) => n.hidden = off[i]); still.remove(); }
  // For ten minutes it opens with the last talk.
  send('look:' + JSON.stringify({ ...seen, until: (chats[0]?.at ?? 0) + 6e5, title: chats[0]?.title ?? '' }));
}, 700); }
addEventListener('resize', look);

for (const c of chats) for (const m of c.messages) if (m.role === 'ai' && !m.blocks?.length) m.error ??= 'Ответ остановлен.';
if (chats[0] && Date.now() - chats[0].at < 6e5) chat = chats[0];
document.body.classList.toggle('side', big); send('pin:' + +pinned); if (big) send('big:1'); send('ready'); draw(); net(); field.focus(); look();
