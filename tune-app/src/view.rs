//! What the window of «Каталог» shows: only words and numbers out of the shop's state and the place where the person is.
//! It draws nothing and asks nobody, so the tests can walk through all of it.
use serde_json::Value;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Place { pub group: String, pub app: String, pub find: String, pub at: f32 }
/// `load`: percent, -1 for "going on, nobody knows how far", -2 for nothing.
#[derive(Clone, PartialEq, Debug)]
pub struct Tile { pub id: String, pub name: String, pub what: String, pub icon: String, pub note: String, pub bad: bool, pub load: i32 }
#[derive(Clone, PartialEq, Debug)]
pub struct Shelf { pub name: String, pub more: String, pub tiles: Vec<Tile> }
#[derive(Clone, PartialEq, Debug)]
pub struct Act { pub text: String, pub act: String, pub main: bool }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Page {
    pub id: String, pub name: String, pub author: String, pub what: String, pub icon: String, pub mine: String, pub acts: Vec<Act>,
    pub job: String, pub bad: bool, pub load: i32, pub form: bool, pub facts: Vec<(String, String)>, pub shots: Vec<String>,
    pub start: String, pub steps: Vec<String>, pub about: Vec<String>, pub more: Vec<(String, String, String)>, pub fine: bool,
}
#[derive(Clone, Default, PartialEq, Debug)]
pub struct View { pub groups: Vec<(String, String, String, bool)>, pub tips: Vec<(String, String)>, pub title: String, pub lead: String, pub shelves: Vec<Shelf>, pub page: Option<Page> }

fn s(v: &Value) -> &str { v.as_str().unwrap_or("") }
fn all(v: &Value) -> &[Value] { v.as_array().map(Vec::as_slice).unwrap_or(&[]) }
fn texts(v: &Value) -> Vec<String> { all(v).iter().map(|t| s(t).into()).collect() }
pub fn cloud(p: &Value) -> bool { p["source"]["winget"].is_null() && p["source"]["release"].is_null() }
fn part(j: &Value) -> i64 { j["part"].as_f64().unwrap_or(0.0) as i64 }
fn stage(j: &Value) -> String {
    let (name, part) = (s(&j["stage"]), part(j));
    let words = match name {
        "wait" => "Ждёт очереди",
        // Until winget names a size, it is not known whether anything is being downloaded.
        "load" if part == 0 => "Готовится. Если Windows спросит разрешение, ответьте «Да»",
        "load" => "Скачивается",
        "set" => "Устанавливается. Если Windows спросит разрешение, ответьте «Да»",
        "browser" => "Войдите в аккаунт в браузере. Он открывается не сразу и может оказаться под этим окном",
        _ => "Проверяю",
    };
    if part > 0 { format!("{words} {part}%") } else { words.into() }
}
fn short(j: &Value) -> String { stage(j).split('.').next().unwrap_or("").into() }
fn load(j: &Value) -> i32 { if j.is_null() || !j["error"].is_null() || j["stage"] == "wait" { -2 } else if part(j) > 0 { part(j) as i32 } else { -1 } }
fn size(n: f64) -> String {
    if n >= 1e9 { format!("{:.1} ГБ", n / 1e9) } else if n >= 1e7 { format!("{:.0} МБ", n / 1e6) } else { format!("{:.1} МБ", n / 1e6) }.replace('.', ",")
}

pub struct Nav { pub state: Value, pub place: Place, trail: Vec<Place>, waiting: Vec<String> }
impl Nav {
    pub fn new(waiting: Vec<String>) -> Self { Nav { state: Value::Null, place: Place::default(), trail: vec![], waiting } }
    fn packages(&self) -> &[Value] { all(&self.state["packages"]) }
    pub fn by(&self, id: &str) -> Option<&Value> { self.packages().iter().find(|p| p["id"] == id) }
    fn has(&self, p: &Value) -> bool { all(&self.state["have"]).contains(&p["id"]) }
    fn job(&self, p: &Value) -> &Value { &self.state["jobs"][s(&p["id"])] }
    fn online(&self) -> bool { self.state["online"] == true }

    /// News from the shop. Whether anything changed, and what to order now: programs go one after another by themselves,
    /// a cloud needs its person and is only shown.
    pub fn tell(&mut self, state: Value) -> (bool, Vec<String>) {
        let changed = state != self.state;
        self.state = state;
        let mut orders = vec![];
        if self.state["counted"] == true && self.online() && !self.waiting.is_empty() {
            let mut shown = String::new();
            for id in std::mem::take(&mut self.waiting) {
                let Some(p) = self.by(&id).filter(|p| !self.has(p)) else { continue };
                if cloud(p) { shown = s(&p["group"]).into(); } else { if shown.is_empty() { shown = s(&p["group"]).into(); } orders.push(format!("get:{id}")); }
            }
            if !shown.is_empty() { self.place = Place { group: shown, ..Default::default() }; }
        }
        (changed || !orders.is_empty(), orders)
    }
    /// Another place, with a way back to where the person was: `at` is how far down.
    pub fn go(&mut self, group: &str, app: &str, at: f32) {
        self.trail.push(Place { at, ..self.place.clone() });
        if self.trail.len() > 50 { self.trail.remove(0); }
        let find = if app.is_empty() { String::new() } else { self.place.find.clone() };
        self.place = Place { group: group.into(), app: app.into(), find, at: 0.0 };
    }
    pub fn can_back(&self) -> bool { !self.trail.is_empty() || !self.place.app.is_empty() }
    pub fn back(&mut self) { match self.trail.pop() { Some(p) => self.place = p, None => self.place.app.clear() } }
    pub fn search(&mut self, words: &str) { self.place.find = words.into(); self.place.app.clear(); self.place.at = 0.0; }

    fn acts(&self, p: &Value) -> Vec<Act> {
        let (id, j, act) = (s(&p["id"]), self.job(p), |text: &str, act: String, main| Act { text: text.into(), act, main });
        if !j.is_null() && j["error"].is_null() { return if j["stage"] == "browser" { vec![act("Отмена", format!("stop:{id}"), false)] } else { vec![] }; }
        if self.has(p) {
            let mut a = vec![act(if cloud(p) { "Открыть «Файлы»" } else { "Открыть" }, format!("run:{id}"), true)];
            if p["after"] == "defaults" { a.push(act("Сделать основным", "open:browser".into(), false)); }
            if cloud(p) { a.push(act("Отключить", format!("off:{id}"), false)); }
            return a;
        }
        if self.online() && (!cloud(p) || self.state["clouds"] == true) { vec![act(if cloud(p) { "Подключить" } else { "Установить" }, format!("get:{id}"), true)] } else { vec![] }
    }
    fn tile(&self, p: &Value) -> Tile {
        let j = self.job(p);
        let bad = !j.is_null() && !j["error"].is_null();
        let note = if bad { "Не получилось".into() } else if !j.is_null() { short(j) } else if self.has(p) { if cloud(p) { "Подключено" } else { "Установлено" }.into() } else { String::new() };
        Tile { id: s(&p["id"]).into(), name: s(&p["name"]).into(), what: s(&p["what"]).into(), icon: s(&p["icon"]).into(), note, bad, load: load(j) }
    }
    fn page(&self, p: &Value) -> Page {
        let (j, mine, sky, known) = (self.job(p), self.has(p), cloud(p), &self.state["facts"][s(&p["id"])]);
        let kind = all(&self.state["groups"]).iter().find(|g| g["id"] == p["group"]).map(|g| s(&g["name"])).unwrap_or("").to_string();
        let open = s(&p["license"]).bytes().any(|b| b.is_ascii_digit());
        let version = [&p["version"], &known["version"]].iter().map(|v| s(v)).find(|v| !v.is_empty()).unwrap_or("").to_string();
        let bytes = p["source"]["size"].as_f64().or(known["size"].as_f64()).map(size).unwrap_or_default();
        let facts = if sky { vec![("Раздел", kind), ("Вход", if p["source"]["webdav"] == true { "Имя и пароль" } else { "Через браузер" }.into()), ("Место на диске", "Не занимает".into()), ("Показывается в", "«Файлах»".into())] }
            else { vec![("Версия", version), ("Размер", bytes), ("Цена", "Бесплатно".into()), ("Лицензия", if open { "Открытый код" } else { "Закрытый код" }.into()), ("Раздел", kind)] };
        let host = s(&p["site"]).trim_start_matches("https://").split('/').next().unwrap_or("").trim_start_matches("www.").to_string();
        let from = p["source"]["winget"].as_str().map(|w| format!("winget: {w}")).unwrap_or(if p["source"]["release"].is_null() { "" } else { "GitHub, выпуск автора" }.into());
        let more = [("Автор", s(&p["author"]).to_string(), String::new()), ("Сайт", host, format!("site:{}", s(&p["id"]))), ("Лицензия", if open { s(&p["license"]).into() } else { String::new() }, String::new()), ("Откуда ставится", from, String::new())];
        let bad = !j.is_null() && !j["error"].is_null();
        Page {
            id: s(&p["id"]).into(), name: s(&p["name"]).into(), author: s(&p["author"]).into(), what: s(&p["what"]).into(), icon: s(&p["icon"]).into(),
            mine: if !mine { "" } else if sky { "Подключено" } else { "Установлено" }.into(), acts: self.acts(p),
            job: if bad { s(&j["error"]).into() } else if j.is_null() { String::new() } else { stage(j) }, bad, load: load(j), form: p["source"]["webdav"] == true && !mine,
            facts: facts.into_iter().filter(|f| !f.1.is_empty()).map(|(k, v)| (k.into(), v)).collect(), shots: texts(&p["shots"]),
            start: if sky && !mine { "Как подключить" } else { "С чего начать" }.into(), steps: if mine || sky { texts(&p["start"]) } else { vec![] }, about: texts(&p["about"]),
            more: more.into_iter().filter(|m| !m.1.is_empty()).map(|(k, v, a)| (k.into(), v, a)).collect(), fine: !sky,
        }
    }

    pub fn view(&mut self) -> View {
        if self.state.is_null() { return View::default(); }
        let mine: Vec<Value> = self.packages().iter().filter(|p| self.has(p)).cloned().collect();
        let mut groups = vec![(String::new(), "Главная".to_string(), "E80F".to_string(), String::new())];
        groups.extend(all(&self.state["groups"]).iter().map(|g| (s(&g["id"]).into(), s(&g["name"]).into(), s(&g["icon"]).into(), s(&g["lead"]).into())));
        if !mine.is_empty() { groups.push(("*".into(), "Установлено".into(), "E73E".into(), "То, что вы поставили или подключили.".into())); }
        if !groups.iter().any(|g| g.0 == self.place.group) { self.place.group.clear(); }
        if self.by(&self.place.app).is_none() { self.place.app.clear(); }
        let (at, find) = (self.place.clone(), self.place.find.trim().to_lowercase());
        let mut v = View::default();
        let of = |id: &str| -> Vec<&Value> { self.packages().iter().filter(|p| p["group"] == id).collect() };
        let shelf = |name: &str, more: &str, l: &[&Value]| Shelf { name: name.into(), more: more.into(), tiles: l.iter().map(|p| self.tile(p)).collect() };
        let shown: Vec<&Value>;
        if let Some(p) = self.by(&at.app) {
            shown = vec![p]; v.page = Some(self.page(p));
            let like: Vec<_> = of(s(&p["group"])).into_iter().filter(|o| o["id"] != p["id"]).take(6).collect();
            if !like.is_empty() { v.shelves.push(shelf("Похожие", "", &like)); }
        } else if !find.is_empty() {
            // The name first, then the line under it, then the rest.
            let rank = |p: &Value| [s(&p["name"]).to_string(), s(&p["what"]).into(), format!("{} {}", s(&p["author"]), texts(&p["about"]).join(" "))].iter().position(|t| t.to_lowercase().contains(&find));
            let mut l: Vec<_> = self.packages().iter().filter_map(|p| Some((rank(p)?, p))).collect(); l.sort_by_key(|x| x.0);
            shown = l.into_iter().map(|x| x.1).collect();
            v.title = if shown.is_empty() { "Ничего не нашлось" } else { "Результаты поиска" }.into();
            if shown.is_empty() { v.lead = "Попробуйте другое слово или посмотрите разделы слева.".into(); } else { v.shelves.push(shelf("", "", &shown)); }
        } else if at.group.is_empty() {
            shown = self.packages().iter().collect();
            for g in &groups { let l = of(&g.0); if !l.is_empty() { v.shelves.push(shelf(&g.1, if l.len() > 6 { &g.0 } else { "" }, &l[..l.len().min(6)])); } }
        } else {
            shown = if at.group == "*" { mine.iter().collect() } else { of(&at.group) };
            if let Some(g) = groups.iter().find(|g| g.0 == at.group) { (v.title, v.lead) = (g.1.clone(), g.3.clone()); }
            v.shelves.push(shelf("", "", &shown));
        }
        if self.state["outdated"] == true { v.tips.push(("Вышла новая версия «Каталога». Обновите Стриж в «Настройках», чтобы видеть всё новое".into(), "settings:fresh".into())); }
        else if self.state["stale"] == true && self.online() { v.tips.push(("Список давно не обновлялся. Возможно, что-то мешает связи с нашим сервером".into(), String::new())); }
        let later = self.waiting.iter().filter(|id| !all(&self.state["have"]).iter().any(|h| h == id.as_str())).count();
        if later > 0 && !self.online() { v.tips.push((format!("Выбранное ({later}) поставлю сам, когда появится интернет. Не закрывайте это окно."), String::new())); }
        else if !self.online() { v.tips.push(("Интернета нет. Уже поставленное работает, а добавить новое можно будет, когда он появится.".into(), String::new())); }
        if later > 0 && self.online() && self.state["counted"] != true { v.tips.push(("Готовлю установку. В первый раз это занимает до пары минут.".into(), String::new())); }
        let away: Vec<_> = self.packages().iter().filter(|p| !self.job(p).is_null() && !shown.iter().any(|x| x["id"] == p["id"])).collect();
        if let Some(first) = away.first() {
            let words = away.iter().map(|p| { let j = self.job(p); format!("{}: {}", s(&p["name"]), if j["error"].is_null() { short(j).to_lowercase() } else { "не получилось".into() }) }).collect::<Vec<_>>().join(" · ");
            v.tips.push((words, format!("page:{}:{}", s(&first["group"]), s(&first["id"]))));
        }
        v.groups = groups.into_iter().map(|g| { let on = g.0 == at.group && (!at.app.is_empty() || find.is_empty()); (g.0, g.1, g.2, on) }).collect();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn pc() -> Value {
        let l: Value = serde_json::from_str(include_str!("../ui/catalog.json")).unwrap();
        json!({ "groups": l["groups"], "packages": l["packages"], "facts": { "vlc": { "version": "3.0.24", "size": 46269360 } }, "have": [], "jobs": {}, "online": true, "clouds": true, "counted": true })
    }
    fn with(more: Value) -> Value { let mut s = pc(); for (k, v) in more.as_object().unwrap() { s[k] = v.clone(); } s }
    fn at(id: &str, state: Value) -> Page { let mut n = Nav::new(vec![]); n.tell(state); n.go("", id, 0.0); n.view().page.unwrap() }
    fn acts(p: &Page) -> Vec<&str> { p.acts.iter().map(|a| a.act.as_str()).collect() }

    #[test]
    fn what_was_picked_starts_by_itself_and_a_cloud_waits() {
        let mut n = Nav::new(vec!["firefox".into(), "google-drive".into()]);
        assert!(n.tell(with(json!({ "counted": false }))).1.is_empty(), "nothing before it is known what is there");
        assert!(n.view().tips[0].0.contains("Готовлю"));
        assert_eq!(n.tell(pc()).1, ["get:firefox"]);
        assert_eq!(n.view().shelves[0].tiles[0].id, "dropbox", "its group is shown");
        assert_eq!(n.tell(pc()), (false, vec![]), "only once");
        let mut n = Nav::new(vec!["firefox".into(), "google-drive".into()]);
        assert!(n.tell(with(json!({ "online": false }))).1.is_empty());
        assert!(n.view().tips[0].0.contains("(2)"));
        assert_eq!(n.tell(pc()).1, ["get:firefox"]);
    }
    #[test]
    fn home_has_a_shelf_for_every_group() {
        let mut n = Nav::new(vec![]); n.tell(pc()); let v = n.view();
        assert_eq!(v.shelves.len(), v.groups.len() - 1);
        assert!(v.shelves.iter().all(|s| (1..=6).contains(&s.tiles.len())));
        let art = v.shelves.iter().find(|s| s.name == "Творчество").unwrap();
        assert_eq!((art.more.as_str(), art.tiles[0].id.as_str()), ("art", "krita"));
    }
    #[test]
    fn a_page_says_what_a_store_says() {
        let p = at("vlc", pc());
        assert!(p.facts.contains(&("Версия".into(), "3.0.24".into())) && p.facts.contains(&("Размер".into(), "46 МБ".into())) && p.facts.contains(&("Лицензия".into(), "Открытый код".into())));
        assert!(p.more.contains(&("Сайт".into(), "videolan.org".into(), "site:vlc".into())));
        assert!(p.steps.is_empty() && p.shots.len() > 1); assert_eq!(acts(&p), ["get:vlc"]);
        for x in all(&pc()["packages"]) { let p = at(s(&x["id"]), pc()); assert!(!p.author.is_empty() && !p.about.is_empty() && !p.facts.is_empty() && !p.icon.is_empty(), "{}", p.id); }
        assert_eq!(size(6_900_000.0), "6,9 МБ"); assert_eq!(size(1_250_000_000.0), "1,2 ГБ");
    }
    #[test]
    fn work_is_told_and_can_be_stopped_only_in_the_browser() {
        let s = with(json!({ "jobs": { "vlc": { "stage": "load", "part": 40 }, "google-drive": { "stage": "browser" }, "chrome": { "error": "Файл не скачался" }, "steam": { "stage": "wait" } } }));
        let p = at("vlc", s.clone()); assert_eq!((p.job.as_str(), p.load, p.acts.len()), ("Скачивается 40%", 40, 0));
        assert_eq!(acts(&at("google-drive", s.clone())), ["stop:google-drive"]);
        let p = at("chrome", s.clone()); assert_eq!((p.job.as_str(), p.bad, p.load), ("Файл не скачался", true, -2)); assert_eq!(acts(&p), ["get:chrome"]);
        assert_eq!(at("steam", s.clone()).load, -2);
        let mut n = Nav::new(vec![]); n.tell(s); n.go("games", "", 0.0); let tip = n.view().tips.pop().unwrap();
        assert!(tip.0.contains("VLC: скачивается 40%") && tip.0.contains("Google Chrome: не получилось") && !tip.0.contains("Steam"), "{}", tip.0);
        assert!(tip.1.starts_with("page:"));
    }
    #[test]
    fn what_is_there_can_be_opened_and_a_cloud_left() {
        let s = with(json!({ "have": ["firefox", "webdav"] }));
        let p = at("firefox", s.clone()); assert_eq!(acts(&p), ["run:firefox", "open:browser"]); assert_eq!((p.mine.as_str(), p.start.as_str(), p.steps.is_empty()), ("Установлено", "С чего начать", false));
        let p = at("webdav", s.clone()); assert_eq!(acts(&p), ["run:webdav", "off:webdav"]); assert!(!p.form);
        assert!(at("webdav", pc()).form);
        let mut n = Nav::new(vec![]); n.tell(s); n.go("*", "", 0.0); assert_eq!(n.view().shelves[0].tiles.len(), 2);
        n.tell(pc()); assert_eq!(n.view().title, "", "the group is gone, so home");
        assert!(at("steam", with(json!({ "online": false }))).acts.is_empty());
        assert!(at("google-drive", with(json!({ "clouds": false }))).acts.is_empty());
    }
    #[test]
    fn searching_and_the_way_back() {
        let mut n = Nav::new(vec![]); n.tell(pc()); n.search("Видео");
        let l: Vec<_> = n.view().shelves[0].tiles.iter().map(|t| t.id.clone()).collect(); let i = |x: &str| l.iter().position(|y| y == x).unwrap();
        assert!(i("kdenlive") < i("discord"), "the name and the line under it come before the description");
        assert!(n.view().groups.iter().all(|g| !g.3));
        n.go("", "vlc", 340.0); n.go("", "obs", 10.0); n.back(); assert_eq!(n.place.app, "vlc");
        n.back(); assert_eq!((n.place.find.as_str(), n.place.at), ("Видео", 340.0)); assert_eq!(n.view().title, "Результаты поиска");
        n.search("ыыы"); assert_eq!(n.view().title, "Ничего не нашлось");
        n.search(""); assert!(!n.can_back() && n.view().title.is_empty());
        n.tell(with(json!({ "outdated": true }))); assert_eq!(n.view().tips[0].1, "settings:fresh");
    }
}
