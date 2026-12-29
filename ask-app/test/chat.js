// The chat and the engine together, with a made-up Google: PW=<playwright module> EXE=<chrome> [SHOTS=<dir>] node chat.js
const { chromium } = require(process.env.PW), fs = require('fs'), path = require('path'), assert = require('assert');
const ui = f => fs.readFileSync(path.join(__dirname, '../ui', f), 'utf8'), shots = process.env.SHOTS;
// "AI mode": the conversation stays on one page and goes on in its own field.
const AI = `<!doctype html><meta charset=utf-8><div role=main><div id=t></div><textarea></textarea></div><script>
const PX = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==';
const say = q => { t.insertAdjacentHTML('beforeend', '<div></div><p></p>'); const [d, p] = [...t.children].slice(-2); d.textContent = q; setTimeout(() => p.textContent = 'Ответ номер ' + t.children.length / 2, 500); if (/погод/i.test(q)) setTimeout(() => p.insertAdjacentHTML('afterend', '<div id=w style="width:420px;padding:16px;background:#1b3a6b;color:#fff;border-radius:16px"><b>Москва −7°</b><div>Снег, ветер 4 м/с</div><canvas width=380 height=120></canvas></div><button style="all:unset;display:block"><span><img width=209 height=157 alt="Кремль" src="'+PX+'"></span></button><button style="all:unset;display:block"><span><img width=209 height=157 src="'+PX+'"></span></button><div role=button style="display:flex;width:300px"><img width=96 height=96 src="'+PX+'"><div><div>Кофейня «Север»</div><div>4,8 ★ Кофе</div></div></div><p>Уютная кофейня на площади.</p>'), 600); if (/погод/i.test(q)) setTimeout(() => t.insertAdjacentHTML('beforeend', '<p>Позднее дополнение.</p>'), 6500); };
say(new URLSearchParams(location.search).get('q')); const f = document.querySelector('textarea'); f.onkeydown = e => { if (e.key === 'Enter') { say(f.value); f.value = ''; } };</script>`;
(async () => {
  const b = await chromium.launch({ executablePath: process.env.EXE }), ctx = await b.newContext({ viewport: { width: 640, height: 680 } });
  const chat = await ctx.newPage(), engine = await ctx.newPage(), said = [], asked = []; let captcha = false;
  for (const p of [chat, engine]) p.on('pageerror', e => { console.error('PAGE ERROR', e.message); process.exitCode = 1; });
  await ctx.route('http://ask.localhost/**', r => { const js = r.request().url().endsWith('chat.js'); r.fulfill({ contentType: (js ? 'text/javascript' : 'text/html') + ';charset=utf-8', body: ui(js ? 'chat.js' : 'index.html') }); });
  await ctx.route('https://www.google.com/**', r => {
    const u = new URL(r.request().url()); asked.push(u.searchParams.get('q'));
    if (captcha && u.pathname === '/search') return r.fulfill({ contentType: 'text/html', body: '<script>location.replace("/sorry/index?q=EgRtoken")</script>' });
    r.fulfill({ contentType: 'text/html;charset=utf-8', body: u.searchParams.get('udm') === '50' && u.searchParams.get('q') !== 'Столица Франции' && u.searchParams.get('q') !== 'погода' ? AI : u.pathname === '/search' ? fs.readFileSync(path.join(__dirname, 'page.html'), 'utf8') : '<p>Я не робот' });
  });
  await engine.exposeFunction('up', m => chat.evaluate(x => __ui(x), m));
  await chat.exposeFunction('up', m => { if (m.startsWith('engine:')) engine.evaluate(x => { __engine(x); }, JSON.parse(m.slice(7))).catch(() => {}); else { said.push(m); if (m.startsWith('shot:')) { const s = JSON.parse(m.slice(5)); engine.screenshot({ type: 'jpeg', fullPage: true, clip: { x: s.x, y: s.y, width: s.w, height: s.h } }).then(b => chat.evaluate(([i, d]) => __shot(i, d), [s.id, b.toString('base64')])); } } });
  for (const p of [chat, engine]) await p.addInitScript('window.ipc = { postMessage: m => window.up(m) }');
  await engine.addInitScript(ui('answer.js') + '\n' + ui('engine.js'));
  await chat.goto('http://ask.localhost/'); await engine.goto('about:blank');
  const shot = n => shots && chat.screenshot({ path: `${shots}/${n}.png` });
  const done = () => chat.waitForFunction(() => document.querySelectorAll('.ai:last-child .acts').length, null, { timeout: 15000 });
  await shot('c0');
  await chat.fill('#text', 'Столица Франции'); await chat.keyboard.press('Enter'); await done();
  let t = await chat.innerText('.ai .text'); assert.match(t, /^Столица Франции — Париж/); assert.doesNotMatch(t, /Обзор|Ещё 1/); assert.equal(await chat.locator('.li').count(), 4); await shot('c1');
  await chat.fill('#text', 'А Италии?'); await chat.keyboard.press('Enter'); await done();
  assert.ok(asked.at(-1).startsWith('А Италии?'), asked.at(-1)); assert.equal(await chat.locator('.me').count(), 2);
  assert.equal(await chat.locator('.ai .text').last().innerText(), 'Ответ номер 1');
  const pages = asked.length; await chat.fill('#text', 'А Испании?'); await chat.keyboard.press('Enter'); await done();
  assert.equal(await chat.locator('.ai .text').last().innerText(), 'Ответ номер 2'); assert.equal(asked.length, pages);
  await chat.fill('#text', 'А какая там погода?'); await chat.keyboard.press('Enter'); await done();
  await chat.waitForSelector('.ai:last-child .card img'); const size = await chat.$eval('.card img', i => [i.naturalWidth, i.clientWidth]); assert.equal(size[0], 452); assert.ok(size[1] > 400);
  assert.equal(await chat.locator('.ai:last-child .pics img').count(), 2); assert.equal(await chat.locator('.ai:last-child .place b').innerText(), 'Кофейня «Север»');
  assert.match(await chat.innerText('.ai:last-child .text'), /Уютная кофейня/); await chat.waitForFunction(() => document.querySelector('.ai:last-child').innerText.includes('Позднее дополнение')); await shot('c4');
  // The words come one after another and all of them come.
  const typed = await chat.evaluate(async () => { const n = document.createElement('div'); document.body.append(n); live = { message: { blocks: [] } }; const p = t => ({ kind: 'p', text: t, runs: [{ t }] }), lens = [], wait = ms => new Promise(r => setTimeout(r, ms));
    text(n, [p('а'.repeat(400))]); await wait(100); lens.push(n.innerText.trim().length); text(n, [p('а'.repeat(400)), p('б'.repeat(500))]); lens.push(n.innerText.trim().length); await wait(2500); lens.push(n.textContent.length, n.querySelectorAll('[hidden]').length, +n.hasAttribute('aria-busy')); live = null; n.remove(); return lens; });
  assert.ok(typed[0] > 5 && typed[0] < 300 && typed[1] >= typed[0] && typed[1] < 400, typed.join()); assert.deepEqual(typed.slice(2), [900, 0, 0]);
  await chat.click('#new'); captcha = true; await chat.fill('#text', 'погода'); await chat.keyboard.press('Enter');
  await chat.waitForSelector('body.page', { state: 'attached', timeout: 8000 }); assert.ok(said.includes('page:1'));
  captcha = false; await engine.goto('https://www.google.com/search?q=' + encodeURIComponent('погода')); await done(); assert.ok(said.includes('page:0'));
  await chat.bringToFront(); await chat.click('#menu'); await chat.waitForTimeout(400); assert.ok(await chat.locator('aside').isVisible()); assert.equal(await chat.locator('.chat').count(), 2); await shot('c2'); await chat.click('#menu');
  await chat.reload(); assert.equal(await chat.locator('.me').count(), 1);   // the chat is kept
  await chat.setViewportSize({ width: 1100, height: 820 }); await chat.click('#size'); await chat.locator('.chat > button:first-child').last().click(); await chat.waitForSelector('.card img'); await chat.waitForSelector('.pics img[src^=data]'); assert.ok(!(await chat.evaluate(() => localStorage.chats)).includes('data:image')); await chat.waitForTimeout(250); await shot('c3');
  assert.ok(said.includes('big:1')); await chat.keyboard.press('Escape'); assert.equal(said.at(-1), 'hide');
  // The page tells what it looks like when it opens: large, with the list and without a talk. The talk on the screen stays.
  await chat.waitForTimeout(900); const look = JSON.parse(said.findLast(m => m.startsWith('look:')).slice(5)), part = p => look.items.filter(i => i.part === p), talk = await chat.locator('.me').count();
  assert.ok(look.big && look.wide === 1100 && look.until > Date.now() && look.field[0] > 260); assert.ok(part('side').some(i => i.text === 'Столица Франции')); assert.equal(part('mid').find(i => i.text).text, 'Чем помочь?'); assert.equal(part('name')[0].text, 'Спросить');
  assert.ok(talk > 0 && await chat.locator('.hi').count() === 0);
  // What was typed before the page was there.
  assert.ok(said.includes('warm')); await chat.evaluate(() => { window.__begin(null, 'черновик'); }); assert.equal(await chat.inputValue('#text'), 'черновик');
  await chat.evaluate(() => { document.getElementById('text').value = ''; window.__begin('Столица Франции', ''); }); assert.equal(await chat.locator('.me').count(), 1); await done(); assert.match(await chat.innerText('.ai .text'), /Париж/);
  // Nothing to speak through: said in words, not in silence. Stopping it ourselves is no fault.
  const speak = error => chat.evaluate(error => { speechSynthesis.speak = u => setTimeout(() => u.onerror({ error })); say('Проверка'); }, error);
  await speak('interrupted'); await chat.waitForTimeout(100); assert.ok(await chat.locator('#mute').isHidden());
  await speak('synthesis-failed'); await chat.waitForSelector('#mute:not([hidden])'); await chat.setViewportSize({ width: 640, height: 680 }); await shot('c6'); await chat.evaluate(() => $('mute').hidden = true);
  // No network: a notice, and the question stays where it was typed.
  await ctx.setOffline(true); await chat.waitForSelector('#net:not([hidden])'); await chat.click('#new'); await chat.fill('#text', 'есть кто?'); await chat.keyboard.press('Enter');
  assert.equal(await chat.inputValue('#text'), 'есть кто?'); assert.equal(await chat.locator('.me').count(), 0); await chat.waitForTimeout(400); await shot('c5');
  await ctx.setOffline(false); await chat.waitForSelector('#net', { state: 'hidden' });
  // Wi-Fi without the internet behind it: the page does not load.
  await ctx.unroute('https://www.google.com/**'); await ctx.route('https://www.google.com/**', r => r.abort('internetdisconnected')); await chat.keyboard.press('Enter');
  await chat.waitForFunction(() => document.querySelector('.ai:last-child .dim, .ai:last-child p')?.innerText.includes('Нет связи с Google'), null, { timeout: 24000 }); assert.ok(said.includes('reset'));
  console.log('ok', asked); await b.close();
})().catch(e => { console.error('FAIL', e.message); process.exit(1); });
