//! «Настройки» and «Справка» are pages made of the same blocks. Here is what stands on them and what a press means;
//! nothing here draws or changes the computer, so the tests can walk through all of it.
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, PartialEq, Debug)]
pub struct Item { pub text: String, pub act: String, pub on: bool }
#[derive(Clone, PartialEq, Debug)]
pub enum Block {
    Title(String), Lead(String), Head(String), Text(String), Bad(String), Bullet(String), Step(usize, String), Line(String, String), Tip(String),
    /// The word after the name, and whether it is a good one.
    Row { name: String, word: String, good: bool, small: String, side: Side },
    Buttons(Vec<Item>), Chips(Vec<Item>),
}
#[derive(Clone, PartialEq, Debug)]
pub enum Side { None, Switch { key: String, on: bool, busy: bool, off: bool }, Button { text: String, act: String, main: bool, off: bool } }
#[derive(Clone, PartialEq, Debug, Default)]
pub struct View { pub tabs: Vec<(String, String, bool)>, pub blocks: Vec<Block>, pub back: bool, pub next: String }
pub trait Pages { fn view(&self) -> View; fn go(&mut self, n: usize); fn press(&mut self, act: &str) -> Vec<String>; fn find(&mut self, _: &str) {} fn tell(&mut self, _: Value) {} fn system(&mut self, _: Value) -> Vec<String> { vec![] } }

fn row(name: &str, small: &str, side: Side) -> Block { Block::Row { name: name.into(), word: String::new(), good: true, small: small.into(), side } }
fn button(text: &str, act: &str) -> Side { Side::Button { text: text.into(), act: act.into(), main: false, off: false } }
fn open(name: &str, small: &str, place: &str) -> Block { row(name, small, button("Открыть", &format!("open:{place}"))) }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tab { Look, Programs, Add, Net, Fresh, Guard, Windows }
const TABS: [(Tab, &str, &str); 7] = [(Tab::Look, "Вид", "E790"), (Tab::Programs, "Программы", "E71D"), (Tab::Add, "Добавить", "E710"), (Tab::Net, "Интернет", "E774"), (Tab::Fresh, "Обновление", "E895"), (Tab::Guard, "Защита", "EA18"), (Tab::Windows, "Windows", "E770")];

pub struct Settings { first: bool, now: usize, tabs: Vec<(Tab, &'static str, &'static str)>, state: Value, busy: HashMap<String, bool>, picked: BTreeSet<String>, list: Value, system: Value, act: String }
impl Settings {
    /// `first` are the questions at the first sign-in: the links to Windows' own settings are of no use there.
    pub fn new(first: bool, page: &str, list: Value) -> Self {
        let tabs: Vec<_> = TABS.into_iter().filter(|t| !first || !matches!(t.0, Tab::Fresh | Tab::Windows)).collect();
        Settings { first, now: tabs.iter().position(|t| t.1 == page).unwrap_or(0), tabs, state: Value::Null, busy: HashMap::new(), picked: BTreeSet::new(), list, system: Value::Null, act: String::new() }
    }
    fn on(&self, key: &str) -> bool { self.busy.get(key).copied().unwrap_or(self.state[key] == true) }
    fn switch(&self, name: &str, small: &str, key: &str) -> Block {
        let bar = matches!(key, "ask" | "files");
        row(name, small, Side::Switch { key: key.into(), on: self.on(key), busy: self.busy.contains_key(key), off: self.state["have"][key] == false || (bar && !self.state.is_null() && !self.on("bar")) })
    }
    fn blocks(&self) -> Vec<Block> {
        let s = &self.state;
        let title = |t: &str| Block::Title(t.into());
        let lead = |t: &str| Block::Lead(t.into());
        match self.tabs[self.now].0 {
            Tab::Look => {
                let mut b = vec![title(if self.first { "Добро пожаловать в Стриж" } else { "Вид" }), lead("Изменения применяются сразу. Вернуть можно в любой момент.")];
                if self.on("bar") && s["barDown"] == true { b.push(Block::Tip("Панель Smooth сейчас не работает, поэтому внизу обычная панель Windows. Так бывает после обновлений. Выключите и включите Smooth, чтобы попробовать снова.".into())); }
                let (memory, threads) = (s["memory"].as_f64().unwrap_or(99.0), s["threads"].as_u64().unwrap_or(99));
                if (memory <= 4.0 || threads <= 2) && !self.on("weak") { b.push(Block::Tip(format!("У этого компьютера {memory} ГБ памяти и потоков процессора: {threads}. Включите режим для слабого ПК, и он будет отзывчивее."))); }
                b.extend([self.switch("Панель Smooth", "Быстрая панель внизу экрана. Если выключить, вернётся обычная панель Windows", "bar"),
                    self.switch("Оформление Стрижа", "Обои, цвета и значки. Если выключить, вернутся обычные, а ваши собственные обои останутся", "look"),
                    self.switch("Анимации", "Плавное появление окон, панели и чата", "animations"),
                    self.switch("Режим для слабого ПК", "Без анимаций и прозрачности. Файлы не индексируются, поэтому поиск по ним хуже, а закрытые приложения из магазина не присылают уведомлений. Windows спросит разрешение", "weak"),
                    open("Размер текста и значков", "Если всё слишком мелкое или крупное", "scale")]);
                b
            }
            Tab::Programs => vec![title("Программы"), lead("Лёгкие замены обычным программам Windows."),
                self.switch("«Спросить» на панели", "Чат с ИИ из поиска Google. Аккаунт не нужен, нужен интернет", "ask"),
                self.switch("Снимки экрана по PrtSc", "Или Win+Shift+S. Быстрее, чем были «Ножницы»", "snip"),
                self.switch("«Файлы» на панели", "Если выключить, на панели будет Проводник", "files"),
                self.switch("Открывать папки в «Файлах»", "Если выключить, папки, «Этот компьютер» и корзину откроет Проводник", "folders"),
                row("Чем открывать PDF", "По умолчанию «Чтение PDF». Сменить можно в параметрах Windows", button("Сменить", "open:pdf")),
                row("Чем открывать фото", "По умолчанию «Фото». Сменить можно в параметрах Windows", button("Сменить", "open:photos"))],
            Tab::Add if self.first => {
                let mut b = vec![title("Что ещё понадобится?"), lead("Отметьте, и «Каталог» поставит это сам, когда вы нажмёте «Готово». Можно пропустить и добавить потом.")];
                // Two of a kind stand side by side, and nothing is chosen for the person.
                for g in self.list["groups"].as_array().into_iter().flatten() {
                    b.push(Block::Head(g["name"].as_str().unwrap_or("").into()));
                    b.push(Block::Chips(self.list["packages"].as_array().into_iter().flatten().filter(|p| p["group"] == g["id"]).filter_map(|p| { let id = p["id"].as_str()?; Some(Item { text: p["name"].as_str()?.into(), act: format!("pick:{id}"), on: self.picked.contains(id) }) }).collect()));
                }
                b
            }
            Tab::Add => vec![title("Добавить"), lead("Облака, браузеры, документы, игры. Ставится одной кнопкой."), row("Каталог", "Есть и в меню, под тем же названием", Side::Button { text: "Открыть".into(), act: "shop:".into(), main: true, off: false })],
            Tab::Net => vec![title("Интернет"), lead("Компьютер работает и без него. Интернет нужен чату, обновлениям и магазину."),
                Block::Row { name: if s.is_null() { "Проверяю…" } else { "" }.into(), word: if s.is_null() { "" } else if s["online"] == true { "Интернет есть" } else { "Интернета нет" }.into(), good: s["online"] == true, small: "Входить в аккаунты Google или Microsoft не нужно".into(), side: button("Настройки сети", "open:network") }],
            Tab::Fresh => self.fresh(),
            Tab::Guard => {
                let (word, text) = match s["guard"].as_u64() {
                    Some(1) => ("Включено", "Windows может не дать запуститься неподписанным программам, а почти все программы сборки не подписаны. Если выключить, защита станет слабее: останется Защитник Windows. Решать вам"),
                    Some(2) => ("Windows ещё решает", "Через какое-то время Windows может включить его сама. Тогда панель, чат и снимки экрана могут перестать запускаться: они не подписаны. Если выключить, защита станет слабее: останется Защитник Windows. Решать вам"),
                    _ => ("Выключено", "Программы сборки работают без помех. Защитник Windows продолжает проверять файлы"),
                };
                vec![title("Защита"), lead("Защитник Windows и обновления включены, мы их не трогаем."),
                    Block::Row { name: "Интеллектуальное управление приложениями".into(), word: if s.is_null() { "" } else { word }.into(), good: s["guard"].as_u64().unwrap_or(0) == 0, small: if s.is_null() { "" } else { text }.into(), side: button("Открыть", "open:guard") },
                    open("Обновления Windows", "Приходят от Microsoft как обычно", "updates")]
            }
            Tab::Windows => vec![title("Windows"), lead("Самое нужное из параметров Windows. Откроется в её окне."),
                open("Экран", "Яркость, размер, второй монитор", "scale"), open("Звук", "Громкость, колонки, микрофон", "sound"), open("Bluetooth и устройства", "Наушники, мышь, телефон", "bluetooth"),
                open("Принтеры и сканеры", "Добавить или проверить", "printers"), open("Установленные программы", "Посмотреть и удалить лишнее", "apps"), open("Питание и сон", "Когда гаснет экран и засыпает компьютер", "power"),
                open("Учётная запись", "Имя, картинка, пароль", "accounts"), open("Язык и клавиатура", "Раскладки и язык системы", "language"), open("Дата и время", "Часовой пояс", "time"),
                open("Все параметры Windows", "Всё остальное. Ещё их можно найти поиском: «Параметры Windows»", "windows")],
        }
    }
    /// Updating, repairing and going back are the same to the page: one at a time, and Windows asks for permission.
    fn fresh(&self) -> Vec<Block> {
        let (v, act) = (&self.system, self.act.as_str());
        let new = &v["new"];
        let (ours, version) = (v["ours"].as_str().unwrap_or(""), new["version"].as_str());
        let side = |text: &str, what: &str, main| Side::Button { text: text.into(), act: format!("system:{what}"), main, off: !act.is_empty() || v.is_null() };
        let mut b = vec![Block::Title("Обновление Стрижа".into()), Block::Lead("Все наши программы обновляются вместе. Ваши файлы и настройки остаются на месте.".into())];
        if v["unfinished"] == true { b.push(Block::Tip("Прошлое обновление прервалось. Нажмите «Починить», чтобы закончить.".into())); }
        let small = match act {
            "update" => "Обновляю. Это займёт несколько минут, компьютером можно пользоваться".into(), "repair" => "Чиню. Это займёт пару минут".into(), "back" => "Возвращаю прошлую версию".into(),
            _ if v.is_null() => String::new(),
            _ if version.is_some() => format!("У вас {ours}. Скачается {} МБ", new["size"]),
            _ if v["end"].is_object() && v["end"]["error"].is_null() => "Готово, программы на месте".into(),
            _ if self.state["online"] == false => "Нет интернета, проверить новую версию нельзя".into(),
            _ => "Новее пока нет".into(),
        };
        b.push(row(&if v.is_null() { "Проверяю…".into() } else { version.map(|n| format!("Вышла версия {n}")).unwrap_or(format!("Версия {ours}")) }, &small, if version.is_some() { side("Обновить", "update", true) } else { Side::None }));
        b.extend(new["notes"].as_array().into_iter().flatten().filter_map(|n| n.as_str()).map(|n| Block::Bullet(plain(n))));
        if let (true, Some(e)) = (act.is_empty(), v["end"]["error"].as_str()) { b.push(Block::Bad(e.into())); }
        b.push(row("Починить", "Если что-то из программ Стрижа пропало или сломалось. Вернёт их на место, ничего вашего не тронет", side("Починить", "repair", false)));
        if let Some(back) = v["back"].as_str() { b.push(row("Вернуть прошлую версию", &format!("Версия {back}. Если новая чем-то не подошла"), side("Вернуть", "back", false))); }
        b
    }
}
/// Notes come from outside and are shown as they are: nothing in them is a mark of ours.
fn plain(t: &str) -> String { t.chars().flat_map(|c| if c.is_ascii_punctuation() { vec!['\\', c] } else { vec![c] }).collect() }

impl Pages for Settings {
    fn view(&self) -> View {
        let last = self.now + 1 == self.tabs.len();
        View { tabs: self.tabs.iter().enumerate().map(|(i, t)| (t.1.into(), t.2.into(), i == self.now)).collect(), blocks: self.blocks(), back: self.first && self.now > 0, next: if !self.first { "" } else if last { "Готово" } else { "Далее" }.into() }
    }
    fn go(&mut self, n: usize) { self.now = n.min(self.tabs.len() - 1); }
    fn press(&mut self, act: &str) -> Vec<String> {
        match act.split_once(':').unwrap_or((act, "")) {
            ("back", _) => { self.now = self.now.saturating_sub(1); vec![] }
            ("next", _) if self.now + 1 < self.tabs.len() => { self.now += 1; vec![] }
            ("next", _) => { let mut out = vec![]; if !self.picked.is_empty() { out.push(format!("shop:{}", self.picked.iter().cloned().collect::<Vec<_>>().join(","))); } out.push("close".into()); out }
            ("pick", id) => { if !self.picked.remove(id) { self.picked.insert(id.into()); } vec![] }
            ("set", key) => {
                if self.state.is_null() || self.busy.contains_key(key) { return vec![]; }
                let on = !self.on(key); self.busy.insert(key.into(), on); vec![format!("set:{key}:{}", on as u8)]
            }
            ("system", what @ ("update" | "repair" | "back")) => { if !self.act.is_empty() { return vec![]; } self.act = what.into(); vec![act.into()] }
            _ => vec![act.into()],
        }
    }
    /// While something is still being applied, the old answer would make its switch jump back.
    fn tell(&mut self, s: Value) { if let Some(done) = s["done"].as_str() { self.busy.remove(done); } self.state = s; }
    fn system(&mut self, s: Value) -> Vec<String> {
        self.act.clear();
        // What is open now is still the program of the old version.
        let again = s["end"].is_object() && s["end"]["error"].is_null() && s["end"]["what"] != "repair";
        self.system = s;
        if again { vec!["again".into()] } else { vec![] }
    }
}

struct Part { name: String, icon: String, words: Vec<String>, blocks: Vec<Block> }
pub struct Guide { parts: Vec<Part>, shown: Vec<usize> }
fn words(t: &str) -> Vec<String> { t.to_lowercase().replace('ё', "е").split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(Into::into).collect() }
impl Guide {
    /// `guide.md`: `# name | icon | other words for it`, the title on the next line, then blocks by the mark a line begins with.
    pub fn new(text: &str) -> Self {
        let mut parts = vec![];
        for p in text.split("\n# ").map(|p| p.trim_start_matches("# ")) {
            let mut lines = p.lines(); let head: Vec<_> = lines.next().unwrap_or("").split('|').map(str::trim).collect();
            let mut blocks = vec![Block::Title(lines.next().unwrap_or("").into())]; let mut n = 0;
            for l in lines.filter(|l| !l.is_empty()) {
                let (mark, rest) = l.split_once(' ').unwrap_or(("", l));
                let two = || rest.split_once('|').map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).unwrap_or_default();
                if mark == "1." { n += 1 } else { n = 0 }
                match mark {
                    "##" => blocks.push(Block::Head(rest.into())), "-" => blocks.push(Block::Bullet(rest.into())), "1." => blocks.push(Block::Step(n, rest.into())), "|" => { let (a, b) = two(); blocks.push(Block::Line(a, b)); }
                    ">" | ">>" => { let (act, text) = two(); let i = Item { text, act, on: mark == ">>" }; if let Some(Block::Buttons(b)) = blocks.last_mut() { b.push(i) } else { blocks.push(Block::Buttons(vec![i])) } }
                    _ => blocks.push(Block::Text(l.into())),
                }
            }
            parts.push(Part { name: head[0].into(), icon: head.get(1).copied().unwrap_or("").into(), words: words(p), blocks });
        }
        Guide { parts, shown: vec![0] }
    }
}
impl Pages for Guide {
    fn view(&self) -> View {
        let mut blocks: Vec<Block> = self.shown.iter().flat_map(|&i| self.parts[i].blocks.clone()).collect();
        if blocks.is_empty() { blocks.push(Block::Text("Ничего не нашлось. Попробуйте одно слово: «снимок», «облако», «медленно».".into())); }
        View { tabs: self.parts.iter().enumerate().map(|(i, p)| (p.name.clone(), p.icon.clone(), self.shown == [i])).collect(), blocks, ..Default::default() }
    }
    fn go(&mut self, n: usize) { self.shown = vec![n.min(self.parts.len() - 1)]; }
    /// By the beginnings of words, so that «снимок» finds «снимки» too.
    fn find(&mut self, ask: &str) {
        let ask: Vec<String> = words(ask).into_iter().map(|w| { let n = w.chars().count(); if n > 5 { w.chars().take(n - 2).collect() } else { w } }).collect();
        if ask.is_empty() { return self.go(0); }
        self.shown = (0..self.parts.len()).filter(|&i| ask.iter().all(|a| self.parts[i].words.iter().any(|w| w.starts_with(a.as_str())))).collect();
    }
    fn press(&mut self, act: &str) -> Vec<String> { vec![act.into()] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn list() -> Value { serde_json::from_str(include_str!("../ui/catalog.json")).unwrap() }
    fn guide() -> Guide { Guide::new(include_str!("../ui/guide.md")) }
    fn pc() -> Value { json!({ "bar": true, "animations": true, "look": true, "folders": true, "weak": false, "ask": true, "files": true, "snip": true, "have": { "bar": true, "snip": true, "files": false, "ask": true }, "memory": 4.0, "threads": 2, "online": false, "guard": 2 }) }
    fn done(mut s: Value, key: &str, on: bool) -> Value { s[key] = on.into(); s["done"] = key.into(); s }
    fn sw(s: &Settings, k: &str) -> (bool, bool, bool) { s.view().blocks.into_iter().find_map(|b| match b { Block::Row { side: Side::Switch { key, on, busy, off }, .. } if key == k => Some((on, busy, off)), _ => None }).unwrap() }
    fn has(s: &impl Pages, t: &str) -> bool { format!("{:?}", s.view().blocks).contains(t) }
    fn acts(v: &View) -> Vec<String> { v.blocks.iter().flat_map(|b| match b { Block::Row { side: Side::Button { act, .. }, .. } => vec![act.clone()], Block::Buttons(b) => b.iter().map(|i| i.act.clone()).collect(), _ => vec![] }).collect() }
    /// Whatever a page offers, the program behind it knows.
    fn known(act: &str) -> bool { let main = include_str!("main.rs"); let (verb, arg) = act.split_once(':').unwrap(); match verb { "open" | "settings" => main.contains(&format!("\"{arg}\" =>")), "shop" => arg.is_empty(), "system" => matches!(arg, "update" | "repair" | "back"), _ => false } }

    #[test]
    fn the_first_questions_from_start_to_end() {
        let mut s = Settings::new(true, "", list());
        assert!(s.press("set:bar").is_empty(), "nothing is known yet");
        s.tell(pc()); assert!(has(&s, "4 ГБ памяти и потоков процессора: 2")); assert!(has(&s, "Добро пожаловать"));
        assert_eq!(s.press("set:animations"), ["set:animations:0"]); assert_eq!(sw(&s, "animations"), (false, true, false)); assert!(s.press("set:animations").is_empty(), "one press at a time");
        s.tell(pc()); assert_eq!(sw(&s, "animations"), (false, true, false), "an older answer does not turn it back");
        let p = done(pc(), "animations", false); s.tell(p.clone()); assert_eq!(sw(&s, "animations"), (false, false, false));
        s.press("set:weak"); assert!(!has(&s, "отзывчивее")); let p = done(p, "weak", true); s.tell(p.clone());
        s.press("set:bar"); let p = done(p, "bar", false); s.tell(p); s.press("next");
        assert!(sw(&s, "ask").2 && sw(&s, "files").2, "no bar, nothing to put on it"); assert!(!sw(&s, "snip").2);
        s.press("next"); for x in ["firefox", "steam", "zoom", "zoom"] { s.press(&format!("pick:{x}")); }
        s.press("next"); assert!(has(&s, "Интернета нет")); s.press("next"); assert!(has(&s, "Windows ещё решает"));
        assert_eq!(s.view().next, "Готово"); s.press("back"); assert_eq!(s.view().next, "Далее"); s.press("next");
        assert_eq!(s.press("next"), ["shop:firefox,steam", "close"]);
        assert_eq!(s.view().tabs.len(), 5);
    }
    #[test]
    fn everything_offered_leads_somewhere() {
        let mut s = Settings::new(false, "Обновление", list()); assert!(s.view().next.is_empty()); assert!(s.view().tabs[4].2, "the page asked for");
        let mut g = guide(); let mut n = 0;
        for i in 0..s.view().tabs.len() { s.go(i); for a in acts(&s.view()) { assert!(known(&a), "{a}"); n += 1; } }
        for i in 0..g.view().tabs.len() { g.go(i); assert!(!g.view().blocks.is_empty()); for a in acts(&g.view()) { assert!(known(&a), "{a}"); n += 1; } }
        assert!(n > 25, "{n}");
        assert_eq!(s.view().tabs.iter().map(|t| t.0.as_str()).collect::<Vec<_>>()[0], "Вид");
    }
    #[test]
    fn updating_repairing_and_going_back() {
        let mut s = Settings::new(false, "Обновление", list()); let v = json!({ "ours": "1.0.0", "new": null, "back": null, "unfinished": false });
        assert!(has(&s, "Проверяю")); s.system(v.clone()); assert!(has(&s, "Версия 1.0.0") && has(&s, "Новее пока нет") && !has(&s, "Обновить\"") && !has(&s, "Вернуть прошлую") && !has(&s, "прервалось"));
        let mut w = v.clone(); w["new"] = json!({ "version": "1.1.0", "size": 290, "notes": ["<b>Быстрее</b> запуск", "Каталог"] }); w["back"] = "0.9.0".into(); w["unfinished"] = true.into();
        s.system(w.clone()); assert!(has(&s, "Вышла версия 1.1.0") && has(&s, "290 МБ") && has(&s, "прервалось") && has(&s, "Версия 0.9.0"));
        assert!(s.view().blocks.contains(&Block::Bullet(r"\<b\>Быстрее\<\/b\> запуск".into())));
        assert_eq!(s.press("system:update"), ["system:update"]); assert!(s.press("system:repair").is_empty()); assert!(has(&s, "несколько минут"));
        let end = |what: &str, error: Value| { let mut e = v.clone(); e["end"] = json!({ "what": what, "error": error }); e };
        assert!(s.system(end("update", "Мало места".into())).is_empty()); assert!(has(&s, "Мало места"));
        s.press("system:repair"); assert!(!has(&s, "Мало места")); assert!(s.system(end("repair", Value::Null)).is_empty()); assert!(has(&s, "на месте"));
        s.press("system:back"); assert_eq!(s.system(end("back", Value::Null)), ["again"]);
    }
    #[test]
    fn the_guide_is_found_by_a_word() {
        let mut g = guide(); assert_eq!(g.view().tabs.len(), 8); assert!(g.view().tabs[0].2);
        for (ask, want) in [("снимок", "Снимки экрана"), ("облако", "Файлы и облака"), ("медленно", "Если компьютер тормозит"), ("скриншот", "Снимки экрана"), ("пуск", "Вернуть обычный вид"), ("ошибка", "Обновления")] { g.find(ask); assert!(has(&g, &format!("Title(\"{want}")), "{ask}"); }
        g.find("щщщ"); assert!(has(&g, "Ничего не нашлось") && g.view().tabs.iter().all(|t| !t.2)); g.find(""); assert!(g.view().tabs[0].2);
        g.go(3); assert!(g.view().blocks.contains(&Block::Step(4, "Облако появится в «Файлах» слева".into())));
        g.go(4); assert!(g.view().blocks.iter().any(|b| matches!(b, Block::Buttons(b) if b.len() == 2 && b[0].on && !b[1].on)));
    }
}
