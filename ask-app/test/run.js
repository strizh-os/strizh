// answer.js against a page built like Google's: PW=<playwright module> EXE=<chrome> node run.js
const { chromium } = require(process.env.PW), fs = require('fs'), path = require('path'), assert = require('assert');
(async () => {
  const b = await chromium.launch({ executablePath: process.env.EXE }), p = await b.newPage();
  await p.setContent(fs.readFileSync(path.join(__dirname, 'page.html'), 'utf8')); await p.waitForTimeout(2300);
  await p.addScriptTag({ content: fs.readFileSync(path.join(__dirname, '../ui/answer.js'), 'utf8').replace('const Answer', 'window.Answer') });
  const r = await p.evaluate(() => { const l = Answer.clean(Answer.blocks(Answer.overview()), { query: 'Столица Франции' }); return { list: l.map(b => (b.kind === 'li' ? '* ' : '') + b.text), speech: Answer.speech(l) }; });
  console.log(r);
  const all = r.list.join('\n');
  assert.ok(r.list[0] === 'Столица Франции — Париж (фр. Paris).' && all.includes('* Места: Лувр, Монмартр.') && all.includes('* Музеи: Орсе, Помпиду.') && all.includes('Рассказать о погоде, или маршрутах?') && all.includes('105,4 км²'));
  assert.doesNotMatch(all, /Обзор|Скрытый|Ещё 1|Сайт о Париже|^\* Википедия|\+1/m); assert.doesNotMatch(r.speech, /уточнить|Подробнее/);
  console.log('ok'); await b.close();
})().catch(e => { console.error('FAIL', e.message); process.exit(1); });
