//! The catalogue: programs and clouds that are not in the build, each set up with one button.
//! What there is comes as a signed list, see catalog/build.py. The page can only name what is in it.
use crate::{folder, online, seal::{self, version, Age, KEYS}, NO_WINDOW};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::{Read, Write},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{mpsc, Arc, Mutex},
    time::{Duration, Instant},
};

const LIST: &str = "https://raw.githubusercontent.com/strizh-os/catalog/main/list/catalog.json";
pub const WAY: &str = if cfg!(feature = "lab") { "=https,file" } else { "=https" };
/// Versions and sizes, looked up every day. Nobody signs them, so they are shown and nothing is decided by them.
const FACTS: &str = "https://raw.githubusercontent.com/strizh-os/catalog/main/list/versions.json";
const MEDIA: &str = "https://raw.githubusercontent.com/strizh-os/catalog/main/media/";
const BUILT_IN: &[u8] = include_bytes!("../ui/catalog.json");

const STATE: &str = r"Software\Strizh";

struct Shop {
    list: Value,
    facts: Value,
    age: Age,
    /// There is a list that needs a newer version of us.
    outdated: bool,
    have: Vec<String>,
    /// `have` is known, or cannot be.
    counted: bool,
    /// Id → what is being done with it, or how it ended.
    jobs: HashMap<String, Value>,
    /// Sign-ins that wait for the browser.
    waiting: HashMap<String, Arc<Mutex<Child>>>,
}
type Say = Arc<dyn Fn(String) + Send + Sync>;

#[derive(Clone)]
pub struct Counter {
    shop: Arc<Mutex<Shop>>, say: Say, queue: mpsc::Sender<String>,
    /// Counting what is installed and asking for a newer list load the disk, so they wait until the window is there.
    begun: Arc<std::sync::Once>,
}

fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command { let mut c = Command::new(program); c.creation_flags(NO_WINDOW).stdin(Stdio::null()); c }
fn cache() -> PathBuf { folder("LOCALAPPDATA").join(r"Strizh\catalog.json") }
fn winget() -> PathBuf { folder("LOCALAPPDATA").join(r"Microsoft\WindowsApps\winget.exe") }

fn load() -> (Age, Value) {
    let own: Value = serde_json::from_slice(BUILT_IN).unwrap_or_default();
    let age = (0, own["serial"].as_u64().unwrap_or(0));
    let kept = || seal::open(&std::fs::read(cache()).ok()?, &std::fs::read_to_string(cache().with_extension("sig")).ok()?, &KEYS, None, age).filter(|(_, v)| fits(v));
    kept().unwrap_or((age, own))
}
/// The number is the time of signing. A list that has not changed for so long may have been kept from us.
fn stale(serial: u64) -> bool { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).is_ok_and(|t| t.as_secs().saturating_sub(serial) > 90 * 24 * 3600) }
/// Made for this version. A newer one may say things this program does not understand.
fn fits(v: &Value) -> bool { v["format"] == 1 && v["needs"].as_str().is_none_or(|n| version(n) <= version(&crate::ours())) }
pub fn fetch(url: &str) -> Option<Vec<u8>> {
    let o = quiet(folder("SystemRoot").join(r"System32\curl.exe")).args(["-fsSL", "--proto", WAY, "--max-time", "20", "--max-filesize", "4000000", url]).output().ok()?;
    o.status.success().then_some(o.stdout)
}
/// The newer list, kept for the next time.
fn renew(now: Age) -> Option<(Age, Value)> {
    let (data, sig) = (fetch(LIST)?, String::from_utf8(fetch(&format!("{LIST}.sig"))?).ok()?);
    let (age, v) = seal::open(&data, &sig, &KEYS, None, (now.0, now.1.saturating_add(1)))?;
    if fits(&v) {
        let _ = std::fs::create_dir_all(cache().parent()?);
        let _ = std::fs::write(cache(), &data);
        let _ = std::fs::write(cache().with_extension("sig"), sig);
        // Pictures the list no longer names.
        let names = String::from_utf8_lossy(&data);
        for f in std::fs::read_dir(pictures()).into_iter().flatten().flatten() { if !names.contains(&*f.path().file_stem().unwrap_or_default().to_string_lossy()) { let _ = std::fs::remove_file(f.path()); } }
    }
    Some((age, v))
}

fn facts(data: &[u8]) -> Value {
    let v: Value = serde_json::from_slice(data).unwrap_or_default();
    let version = |v: &Value| v.as_str().filter(|v| v.len() <= 40 && v.starts_with(|c: char| c.is_ascii_digit()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+' | b'_'))).map(String::from);
    v.as_object().into_iter().flatten().filter_map(|(k, f)| Some((k.clone(), json!({ "version": version(&f["version"])?, "size": f["size"].as_u64() })))).collect::<serde_json::Map<_, _>>().into()
}
fn facts_kept() -> PathBuf { cache().with_file_name("versions.json") }

fn pictures() -> PathBuf { cache().with_file_name("media") }
fn hash(b: &[u8]) -> String { use sha2::{Digest, Sha256}; Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect() }
/// A picture is named by its own sum, which the signed list holds. Icons come with the build, the rest when somebody looks at it.
pub fn picture(name: &str) -> Option<Vec<u8>> {
    if name.len() != 64 || !name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) { return None; }
    let (file, whole) = (format!("{name}.webp"), |b: &Vec<u8>| hash(b) == name);
    if let Some(b) = [crate::home().join("catalog"), pictures()].iter().find_map(|d| std::fs::read(d.join(&file)).ok().filter(whole)) { return Some(b); }
    let b = fetch(&format!("{MEDIA}{file}")).filter(whole)?;
    let _ = std::fs::create_dir_all(pictures());
    let _ = std::fs::write(pictures().join(file), &b);
    Some(b)
}
/// The page of the author. The address goes to Explorer, which opens it in the browser.
fn site(p: &Value) -> Option<&str> { p["site"].as_str().filter(|u| u.starts_with("https://") && u.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b':' | b'/' | b'.' | b'-' | b'_'))) }

/// The same limits build.py has. Whoever gets our key must not get further than wrong words in a list.
const CLOUDS: [&str; 6] = ["drive", "onedrive", "dropbox", "box", "pcloud", "mega"];
fn cloud(source: &Value) -> Option<(&str, Vec<String>)> {
    let kind = source["cloud"].as_str().filter(|k| CLOUDS.contains(k))?;
    let options = source["options"].as_object().into_iter().flatten().map(|(k, v)| v.as_str().filter(|v| k == "scope" && v.bytes().all(|b| b.is_ascii_lowercase() || b == b'.')).map(|v| format!("{k}={v}")));
    Some((kind, options.collect::<Option<_>>()?))
}
fn winget_id(source: &Value) -> Option<&str> {
    source["winget"].as_str().filter(|w| w.starts_with(|c: char| c.is_ascii_alphanumeric()) && w.contains('.') && w.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+' | b'_')))
}
/// A program of ours: the address, size and sum of its msi, which installs for one person and needs no administrator.
fn release(source: &Value) -> Option<(&str, u64, &str)> {
    let (url, size, sum) = (source["release"].as_str()?, source["size"].as_u64()?, source["sha256"].as_str()?);
    (url.ends_with(".msi") && url.contains("/releases/download/") && crate::update::file_of_ours(url, "https://github.com/strizh-os/", size, sum)).then_some((url, size, sum))
}
/// The name becomes the name of a section in the file of rclone.
fn plain(name: &str) -> bool { (2..=40).contains(&name.chars().count()) && name.chars().all(|c| c.is_alphanumeric() || " .()+-_".contains(c)) }

// Clouds: accounts of rclone, which «Файлы» shows through its add-on hyperdrive.

fn rclone() -> Option<PathBuf> {
    let root = folder("LOCALAPPDATA").join(r"rustyfiles-addons\hyperdrive");
    let v: Value = serde_json::from_slice(&std::fs::read(root.join("installed.json")).ok()?).ok()?;
    Some(root.join(v["version"].as_str()?).join(v["exe"].as_str()?)).filter(|p| p.exists())
}
fn ours() -> PathBuf { crate::home().join(r"programs\hyperdrive") }
/// The add-on comes with the first cloud: without one it only takes room and memory, and «Файлы» talks of it in English.
fn add_on() -> Option<PathBuf> {
    if let Some(r) = rclone() { return Some(r); }
    let root = folder("LOCALAPPDATA").join(r"rustyfiles-addons\hyperdrive");
    let old = std::fs::create_dir_all(&root).is_ok() && std::fs::write(root.join("installed.json"), "{}").is_ok();
    if !old || crate::update::cloud(&root, &ours()).is_err() || rclone().is_none() { let _ = std::fs::remove_file(root.join("installed.json")); }
    rclone()
}
/// A program that shows its own drives in «Файлы» through the same add-on.
fn for_clouds(p: &Value) -> bool { p["after"] == "clouds" }
/// What «Файлы» needs to show the clouds, in its settings.
fn switched_on(settings: &str) -> String {
    let rest: String = settings.split_inclusive('\n').filter(|l| !l.trim_start().starts_with("hyperdrive_enabled")).collect();
    // First, because what follows a section belongs to it.
    format!("hyperdrive_enabled = true\n{rest}")
}
/// «Файлы» writes its settings when it closes, over whatever others have written meanwhile. So it is closed first, the way a person does it,
/// and opened again. It does not close while it copies something: then this is done at the next sign-in.
fn show_clouds() {
    let file = folder("APPDATA").join(r"rustyfiles\settings.toml");
    let now = || std::fs::read_to_string(&file).unwrap_or_default();
    if now().lines().any(|l| l.split_whitespace().collect::<String>() == "hyperdrive_enabled=true") { return; }
    let open = crate::guard::runs("rustyfiles.exe");
    if open {
        let _ = quiet(folder("SystemRoot").join(r"System32\taskkill.exe")).args(["/IM", "rustyfiles.exe"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
        for _ in 0..40 { if !crate::guard::runs("rustyfiles.exe") { break; } std::thread::sleep(Duration::from_millis(200)); }
        if crate::guard::runs("rustyfiles.exe") { crate::put_text(STATE, "clouds", "later"); return; }
    }
    let _ = file.parent().map(std::fs::create_dir_all);
    let _ = std::fs::write(&file, switched_on(&now()));
    if open { let _ = Command::new(crate::guard::files()).spawn(); }
}
/// At sign-in, before anybody opens «Файлы».
pub fn finish_clouds() {
    if crate::text(STATE, "clouds").as_deref() == Some("later") { show_clouds(); crate::put_text(STATE, "clouds", ""); }
}
/// Files up to 1.3.4 reads the local one. Later versions move it.
fn accounts() -> PathBuf {
    let new = folder("APPDATA").join(r"rustyfiles\rclone\rclone.conf");
    if new.exists() { new } else { folder("LOCALAPPDATA").join(r"rustyfiles\rclone\rclone.conf") }
}
/// Names of the accounts that are complete: a sign-in that was given up leaves a piece without a token.
fn clouds(config: &str) -> Vec<String> {
    let mut all: Vec<(String, bool)> = vec![];
    for line in config.lines().map(str::trim) {
        if let Some(n) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) { all.push((n.into(), false)); }
        else if let (Some(last), Some((k, v))) = (all.last_mut(), line.split_once('=')) { last.1 |= matches!(k.trim(), "token" | "pass") && !v.trim().is_empty(); }
    }
    all.into_iter().filter(|a| a.1).map(|a| a.0).collect()
}

/// The accounts without one of them. Starting rclone for this takes half a minute on a slow disk.
fn without(config: &str, name: &str) -> String {
    let mut skip = false;
    config.split_inclusive('\n').filter(|l| {
        let l = l.trim();
        if l.starts_with('[') { skip = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) == Some(name); }
        !skip
    }).collect()
}
fn trial() -> PathBuf { folder("LOCALAPPDATA").join(r"Strizh\server.conf") }
/// The password goes to this address, so nobody on the way may read it. Storage at home seldom has a certificate.
fn safe(url: &str) -> bool {
    if url.starts_with("https://") { return true; }
    let Some(host) = url.strip_prefix("http://").and_then(|u| u.split(['/', '?', '#']).next()).filter(|h| !h.contains('@')) else { return false };
    let host = host.rsplit_once(':').filter(|(_, p)| p.bytes().all(|b| b.is_ascii_digit())).map_or(host, |h| h.0);
    host == "localhost" || host.ends_with(".local") || host.parse::<std::net::Ipv4Addr>().is_ok_and(|a| a.is_private() || a.is_loopback())
}
fn forget(name: &str) {
    if let Ok(old) = std::fs::read_to_string(accounts()) { let _ = std::fs::write(accounts(), without(&old, name)); }
}

/// «12.5 MB / 60.0 MB» in what winget prints while it downloads.
fn progress(line: &str) -> Option<u64> {
    let (a, b) = line.split_once(" / ")?;
    let size = |n: &str, unit: &str| -> Option<f64> {
        let scale = match unit.trim_end_matches(|c: char| !c.is_alphanumeric()) { "B" | "Б" => 1.0, "KB" | "КБ" => 1e3, "MB" | "МБ" => 1e6, "GB" | "ГБ" => 1e9, _ => return None };
        Some(n.replace(',', ".").parse::<f64>().ok()? * scale)
    };
    let mut left = a.split_whitespace().rev();
    let (unit, n) = (left.next()?, left.next()?);
    let mut right = b.split_whitespace();
    let (done, all) = (size(n, unit)?, size(right.next()?, right.next()?)?);
    (all > 0.0).then(|| (done / all * 100.0).clamp(0.0, 100.0) as u64)
}

/// Every id winget knows as installed.
fn installed() -> Option<Vec<String>> {
    let f = std::env::temp_dir().join("strizh-installed.json");
    let _ = std::fs::remove_file(&f);
    quiet(winget()).args(["export", "--source", "winget", "--accept-source-agreements", "--disable-interactivity", "-o"]).arg(&f).output().ok()?;
    let v: Value = serde_json::from_slice(&std::fs::read(&f).ok()?).ok()?;
    let _ = std::fs::remove_file(&f);
    Some(v["Sources"].as_array()?.iter().flat_map(|s| s["Packages"].as_array().cloned().unwrap_or_default()).filter_map(|p| p["PackageIdentifier"].as_str().map(String::from)).collect())
}

/// The shortcut of a program in the menu.
fn shortcut(name: &str) -> Option<PathBuf> {
    fn find(dir: PathBuf, name: &str, deep: u8) -> Option<PathBuf> {
        let all: Vec<_> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).collect();
        let fits = |p: &&PathBuf| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) && p.file_stem().is_some_and(|s| { let s = s.to_string_lossy(); s == name || s.strip_prefix(name).is_some_and(|r| r.starts_with(' ')) });
        let here = all.iter().filter(fits).min_by_key(|p| p.as_os_str().len()).cloned();
        here.or_else(|| all.into_iter().filter(|p| deep > 0 && p.is_dir()).find_map(|p| find(p, name, deep - 1)))
    }
    let menu = r"Microsoft\Windows\Start Menu\Programs";
    [folder("APPDATA").join(menu), folder("ProgramData").join(menu)].into_iter().find_map(|d| find(d, name, 2))
}

impl Counter {
    pub fn open(say: impl Fn(String) + Send + Sync + 'static) -> Counter {
        let (queue, todo) = mpsc::channel::<String>();
        let (age, list) = load();
        let c = Counter { shop: Arc::new(Mutex::new(Shop { list, facts: facts(&std::fs::read(facts_kept()).unwrap_or_default()), age, outdated: false, have: vec![], counted: false, jobs: HashMap::new(), waiting: HashMap::new() })), say: Arc::new(say), queue, begun: Arc::new(std::sync::Once::new()) };
        // Left if the power went away while a server was being tried.
        let _ = std::fs::remove_file(trial());
        let me = c.clone();
        // One installer at a time: Windows allows no more.
        std::thread::spawn(move || for id in todo { me.install(&id); });
        c
    }
    fn begin(&self) {
        let me = self.clone();
        std::thread::spawn(move || {
            let other = me.clone();
            // The first count on a new computer takes a minute: winget gets its own list.
            std::thread::spawn(move || other.count());
            let other = me.clone();
            std::thread::spawn(move || if let Some(d) = fetch(FACTS) {
                let f = facts(&d);
                if f.as_object().is_some_and(|f| !f.is_empty()) { let _ = std::fs::create_dir_all(pictures()); let _ = std::fs::write(facts_kept(), &d); other.shop.lock().unwrap().facts = f; other.tell(); }
            });
            let now = me.shop.lock().unwrap().age;
            if let Some((age, v)) = renew(now) { { let mut s = me.shop.lock().unwrap(); if fits(&v) { (s.age, s.list) = (age, v); } else { s.outdated = true; } } me.tell(); }
        });
    }

    fn package(&self, id: &str) -> Option<Value> { self.shop.lock().unwrap().list["packages"].as_array()?.iter().find(|p| p["id"] == id).cloned() }

    fn tell(&self) { (self.say)(self.now()); }
    pub fn now(&self) -> String {
        let config = std::fs::read_to_string(accounts()).unwrap_or_default();
        let s = self.shop.lock().unwrap();
        let clouds = clouds(&config);
        let have: Vec<&str> = s.list["packages"].as_array().into_iter().flatten().filter(|p| match p["source"]["winget"].as_str() {
            Some(w) => s.have.iter().any(|h| h.eq_ignore_ascii_case(w)),
            None if p["source"]["release"].is_string() => p["open"].as_str().and_then(shortcut).is_some(),
            None => clouds.iter().any(|c| p["name"] == c.as_str()),
        }).filter_map(|p| p["id"].as_str()).collect();
        let v = json!({ "groups": s.list["groups"], "packages": s.list["packages"], "facts": s.facts, "have": have, "jobs": s.jobs, "online": online(), "counted": s.counted, "outdated": s.outdated, "stale": stale(s.age.1), "clouds": rclone().is_some() || crate::guard::files().exists() && ours().exists() });
        v.to_string()
    }
    fn job(&self, id: &str, v: Option<Value>) {
        { let mut s = self.shop.lock().unwrap(); match v { Some(v) => { s.jobs.insert(id.into(), v); } None => { s.jobs.remove(id); } } }
        self.tell();
    }
    fn count(&self) {
        if !winget().exists() {
            // On a new account Windows adds it a little later. This does not wait.
            let _ = quiet(crate::powershell()).args(["-NoProfile", "-Command", "Add-AppxPackage -RegisterByFamilyName -MainPackage Microsoft.DesktopAppInstaller_8wekyb3d8bbwe"]).status();
        }
        let h = installed();
        { let mut s = self.shop.lock().unwrap(); s.counted = true; if let Some(h) = h { s.have = h; } }
        self.tell();
    }

    /// What the page asks for: `verb:id`, and for one's own server the fields after it.
    pub fn ask(&self, message: &str) {
        let (verb, rest) = message.split_once(':').unwrap_or((message, ""));
        if verb == "look" { self.tell(); return self.begun.call_once(|| self.begin()); }
        let (id, more) = rest.split_once(':').unwrap_or((rest, ""));
        let Some(p) = self.package(id) else { return };
        let (me, id, more) = (self.clone(), id.to_string(), more.to_string());
        match verb {
            "get" if p["source"]["winget"].is_string() || p["source"]["release"].is_string() => {
                if self.shop.lock().unwrap().jobs.get(&id).is_some_and(|j| j["error"].is_null()) { return; }
                self.job(&id, Some(json!({ "stage": "wait" })));
                let _ = self.queue.send(id);
            }
            "get" if p["source"]["cloud"].is_string() => { std::thread::spawn(move || me.sign_in(&id, &p)); }
            "get" if p["source"]["webdav"] == true => { std::thread::spawn(move || me.server(&id, &p, &more)); }
            "stop" => { let c = self.shop.lock().unwrap().waiting.remove(&id); if let Some(c) = c { let _ = c.lock().unwrap().kill(); } }
            "off" if p["source"]["winget"].is_null() && p["source"]["release"].is_null() => if let Some(name) = p["name"].as_str() {
                forget(name);
                self.job(&id, None);
            },
            "site" => if let Some(u) = site(&p) { let _ = Command::new("explorer.exe").arg(u).spawn(); },
            "run" => {
                // Installed by itself or before this was thought of.
                if for_clouds(&p) && rclone().is_none() { std::thread::spawn(|| if add_on().is_some() { show_clouds(); }); }
                let files = folder("LOCALAPPDATA").join(r"rustyfiles\current\rustyfiles.exe");
                match p["open"].as_str() {
                    Some(n) => if let Some(l) = shortcut(n) { let _ = Command::new("explorer.exe").arg(l).spawn(); } else { self.job(&id, Some(json!({ "error": "Не нашёл её в меню. Поищите по названию" }))); },
                    None => { let _ = Command::new(files).spawn(); }
                }
            }
            _ => {}
        }
    }

    fn install(&self, id: &str) {
        let Some(package) = self.package(id) else { return };
        if package["source"]["release"].is_string() {
            let r = match release(&package["source"]) { Some(r) => self.bring(id, r), None => Err("В списке ошибка, поэтому установка остановлена".into()) };
            if r.is_ok() && for_clouds(&package) && add_on().is_some() { show_clouds(); }
            return self.job(id, r.err().map(|e| json!({ "error": e })));
        }
        let Some(what) = winget_id(&package["source"]) else { return };
        self.job(id, Some(json!({ "stage": "load" })));
        let child = quiet(winget()).args(["install", "--id", what, "-e", "--source", "winget", "--silent", "--accept-source-agreements", "--accept-package-agreements", "--disable-interactivity"]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
        let Ok(mut child) = child else { return self.job(id, Some(json!({ "error": "В этой Windows нет установщика winget. Обновите «Установщик приложений» в Microsoft Store" }))) };
        let (mut line, mut buf, mut shown, mut at) = (Vec::new(), [0u8; 4096], None, Instant::now());
        if let Some(mut out) = child.stdout.take() {
            while let Ok(n @ 1..) = out.read(&mut buf) {
                for b in &buf[..n] {
                    if !matches!(b, b'\r' | b'\n') { line.push(*b); continue; }
                    let now = progress(&String::from_utf8_lossy(&line));
                    line.clear();
                    if now.is_some() && now != shown && at.elapsed() > Duration::from_millis(150) || now == Some(100) && shown != now {
                        (shown, at) = (now, Instant::now());
                        self.job(id, Some(if now == Some(100) { json!({ "stage": "set" }) } else { json!({ "stage": "load", "part": now }) }));
                    }
                }
            }
        }
        let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1) as u32;
        if let Some(h) = installed() { self.shop.lock().unwrap().have = h; }
        let there = self.shop.lock().unwrap().have.iter().any(|h| h.eq_ignore_ascii_case(what));
        self.job(id, if code == 0 || there { None } else { Some(json!({ "error": refusal(code) })) });
    }

    fn bring(&self, id: &str, (url, size, sum): (&str, u64, &str)) -> Result<(), String> {
        let dir = folder("LOCALAPPDATA").join(r"Strizh\load");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|_| "Не получилось сохранить файл".to_string())?;
        let file = dir.join(format!("{id}.msi"));
        let done = self.load(id, url, size, &file).and_then(|_| {
            if crate::update::sum(&file).ok().as_deref() != Some(sum) { return Err(refusal(0x8A15_0011)); }
            self.job(id, Some(json!({ "stage": "set" })));
            let code = quiet(folder("SystemRoot").join(r"System32\msiexec.exe")).arg("/i").arg(&file).args(["/qn", "/norestart"]).status().ok().and_then(|s| s.code()).unwrap_or(-1) as u32;
            if code == 0 { Ok(()) } else { Err(refusal(code)) }
        });
        let _ = std::fs::remove_dir_all(&dir);
        done
    }
    fn load(&self, id: &str, url: &str, size: u64, file: &std::path::Path) -> Result<(), String> {
        let fail = || refusal(0x8A15_0008);
        let mut child = quiet(folder("SystemRoot").join(r"System32\curl.exe")).args(["-fsSL", "--proto", "=https", "--retry", "3", "--speed-limit", "1000", "--speed-time", "60", "--max-filesize", &size.to_string(), "-o"]).arg(file).arg(url).spawn().map_err(|_| fail())?;
        let mut shown = 0;
        loop {
            if let Some(s) = child.try_wait().map_err(|_| fail())? { return if s.success() { Ok(()) } else { Err(fail()) }; }
            let part = std::fs::metadata(file).map_or(0, |m| m.len() * 100 / size).min(99);
            if part != shown { shown = part; self.job(id, Some(json!({ "stage": "load", "part": part }))); }
            std::thread::sleep(Duration::from_millis(500));
        }
    }

    fn sign_in(&self, id: &str, p: &Value) {
        let (Some(r), Some((kind, options)), Some(name)) = (add_on(), cloud(&p["source"]), p["name"].as_str().filter(|n| plain(n))) else { return };
        let file = accounts();
        let _ = file.parent().map(std::fs::create_dir_all);
        let mut c = quiet(&r);
        c.args(["config", "create", name, kind]).args(options);
        let Ok(child) = c.arg("--config").arg(&file).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { return };
        let child = Arc::new(Mutex::new(child));
        // They all take the answer of the browser at the same address, so a second one cannot wait beside the first.
        for (_, old) in self.shop.lock().unwrap().waiting.drain() { let _ = old.lock().unwrap().kill(); }
        self.shop.lock().unwrap().waiting.insert(id.into(), child.clone());
        self.job(id, Some(json!({ "stage": "browser" })));
        let ok = loop {
            if let Ok(Some(s)) = child.lock().unwrap().try_wait() { break s.success(); }
            std::thread::sleep(Duration::from_millis(300));
        };
        // Not there any more: the person gave it up, or began another one.
        let given_up = { let mut s = self.shop.lock().unwrap(); let mine = s.waiting.get(id).is_some_and(|w| Arc::ptr_eq(w, &child)); if mine { s.waiting.remove(id); } !mine };
        if given_up && self.shop.lock().unwrap().waiting.contains_key(id) { return; }
        let ok = ok && clouds(&std::fs::read_to_string(&file).unwrap_or_default()).iter().any(|c| c == name);
        if ok { show_clouds(); } else { forget(name); }
        self.job(id, if ok || given_up { None } else { Some(json!({ "error": "Вход не закончен. Попробуйте ещё раз" })) });
    }

    /// `more` is JSON with url, user and pass.
    fn server(&self, id: &str, p: &Value, more: &str) {
        let (Some(r), Some(name), Ok(v)) = (add_on(), p["name"].as_str().filter(|n| plain(n)), serde_json::from_str::<Value>(more)) else { return };
        let field = |k: &str| v[k].as_str().unwrap_or("").trim().to_string();
        let (url, user, pass) = (field("url"), field("user"), field("pass"));
        let fail = |t: &str| self.job(id, Some(json!({ "error": t })));
        if [&url, &user, &pass].iter().any(|s| s.is_empty() || s.contains(['\r', '\n'])) { return fail("Заполните все поля"); }
        if !safe(&url) { return fail("Адрес должен начинаться с https://, иначе пароль увидят другие в сети. Без него можно только к серверу у вас дома"); }
        self.job(id, Some(json!({ "stage": "check" })));
        // Through its input: other programs can read a command line.
        let hidden = quiet(&r).args(["obscure", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok().and_then(|mut c| { c.stdin.take()?.write_all(pass.as_bytes()).ok()?; c.wait_with_output().ok() }).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty());
        let Some(hidden) = hidden else { return fail("Не получилось сохранить пароль") };
        let vendor = if url.contains("/remote.php/") { "nextcloud" } else { "other" };
        let section = format!("[{name}]\ntype = webdav\nurl = {url}\nvendor = {vendor}\nuser = {user}\npass = {hidden}\n");
        // Tried on its own first, so that a mistake does not reach the real file.
        let trial = trial();
        let ok = std::fs::write(&trial, &section).is_ok() && quiet(&r).args(["lsf", "--max-depth", "1", "--retries", "1", "--low-level-retries", "1", "--contimeout", "10s", "--timeout", "20s", &format!("{name}:"), "--config"]).arg(&trial).output().is_ok_and(|o| o.status.success());
        let _ = std::fs::remove_file(&trial);
        if !ok { return fail("Сервер не ответил или не принял имя и пароль"); }
        let file = accounts();
        let _ = file.parent().map(std::fs::create_dir_all);
        let old = without(&std::fs::read_to_string(&file).unwrap_or_default(), name);
        let ok = std::fs::write(&file, format!("{}\n{section}", old.trim_end()).trim_start()).is_ok();
        if ok { show_clouds(); }
        self.job(id, if ok { None } else { Some(json!({ "error": "Не получилось сохранить" })) });
    }
}

fn refusal(code: u32) -> String {
    match code {
        0x8A15_0011 => "Скачанный файл не прошёл проверку, поэтому установка остановлена. Попробуйте позже".into(),
        0x8A15_0008 => "Файл не скачался. Проверьте интернет и попробуйте ещё раз".into(),
        0x8A15_010C | 1602 | 1223 => "Установка отменена. Windows спрашивает разрешение, на него нужно ответить «Да»".into(),
        0x8A15_0109 | 0x8A15_010A | 3010 => "Нужно перезагрузить компьютер, чтобы закончить".into(),
        _ => format!("Не получилось установить (код {code:X}). Попробуйте ещё раз"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clouds_are_switched_on_once() {
        assert_eq!(switched_on("run = false\nhyperdrive_enabled = false\n[view]\nx = 1\n"), "hyperdrive_enabled = true\nrun = false\n[view]\nx = 1\n");
        assert_eq!(switched_on(""), "hyperdrive_enabled = true\n");
    }
    #[test]
    fn progress_is_read_in_any_language() {
        assert_eq!(progress("  ██████▒▒▒▒  15.0 MB / 60.0 MB"), Some(25));
        assert_eq!(progress("  ██████  1,50 МБ / 1,50 МБ"), Some(100));
        assert_eq!(progress("Copyright / Microsoft"), None);
    }
    #[test]
    fn only_finished_accounts_count() {
        assert_eq!(clouds("[Google Диск]\ntype = drive\ntoken = {\"a\":1}\n\n[Dropbox]\ntype = dropbox\n[Свой сервер]\npass = x"), ["Google Диск", "Свой сервер"]);
    }
    #[test]
    fn forgetting_one_account_keeps_the_others() {
        let all = "[Dropbox]\ntype = dropbox\n\n[Диск]\ntype = drive\ntoken = {\"a\":[1]}\n\n[Диск 2]\npass = x\n";
        assert_eq!(without(all, "Диск"), "[Dropbox]\ntype = dropbox\n\n[Диск 2]\npass = x\n");
        assert_eq!(without(all, "Нет такого"), all);
    }
    #[test]
    fn a_password_only_goes_where_nobody_listens() {
        for good in ["https://cloud.example.ru/dav", "http://192.168.1.5:8080/dav", "http://nas.local/", "http://localhost"] { assert!(safe(good), "{good}"); }
        for bad in ["http://example.ru/", "http://8.8.8.8/", "http://192.168.1.5@evil.ru/", "http://192.168.1.5.evil.ru/", "ftp://192.168.1.5/"] { assert!(!safe(bad), "{bad}"); }
    }
    #[test]
    fn a_signed_list_cannot_do_more_than_a_list() {
        assert_eq!(cloud(&json!({ "cloud": "drive", "options": { "scope": "drive" } })), Some(("drive", vec!["scope=drive".into()])));
        for bad in [json!({ "cloud": "sftp", "options": { "ssh": "cmd" } }), json!({ "cloud": "drive", "options": { "token_url": "x" } }), json!({ "cloud": "drive", "options": { "scope": "a b" } })] { assert_eq!(cloud(&bad), None); }
        assert!(winget_id(&json!({ "winget": "VideoLAN.VLC" })).is_some());
        for bad in ["--manifest", "-e.x", "VLC", "a.b c"] { assert!(winget_id(&json!({ "winget": bad })).is_none()); }
        let (url, sum) = ("https://github.com/strizh-os/tg-cloud/releases/download/v1.9.2/TG-Cloud-1.9.2.msi", "a".repeat(64));
        assert!(release(&json!({ "release": url, "size": 5, "sha256": sum })).is_some());
        for bad in [url.replace("strizh-os", "other"), url.replace(".msi", ".exe"), url.replace("/v1", "/../v1"), url.replace("https", "http"), format!("-o{url}")] { assert!(release(&json!({ "release": bad, "size": 5, "sha256": sum })).is_none(), "{bad}"); }
        assert!(release(&json!({ "release": url, "size": 5, "sha256": "abc" })).is_none() && release(&json!({ "release": url, "size": 0, "sha256": sum })).is_none());
        assert!(site(&json!({ "site": "https://www.videolan.org/vlc/" })).is_some());
        for bad in ["http://a.b/", "file:///c:/x.exe", "https://a.b/\" /select", "https://a.b/ c", "C:\\x.exe"] { assert!(site(&json!({ "site": bad })).is_none(), "{bad}"); }
        assert!(plain("Google Диск") && !plain("a]\n[b"));
        let own: Value = serde_json::from_slice(BUILT_IN).unwrap();
        for p in own["packages"].as_array().unwrap() { let s = &p["source"]; assert!(plain(p["name"].as_str().unwrap()) && (cloud(s).is_some() || winget_id(s).is_some() || release(s).is_some() || s["webdav"] == true), "{p}"); assert!(site(p).is_some(), "{p}"); }
    }
    #[test]
    fn unsigned_facts_are_only_versions_and_sizes() {
        assert_eq!(facts(br#"{"vlc":{"version":"3.0.24","size":5,"x":1},"a":{"version":"<b>"},"b":{"version":"1 2"},"c":{"size":3}}"#), json!({ "vlc": { "version": "3.0.24", "size": 5 } }));
        assert_eq!(facts(b"nonsense"), json!({}));
    }
    #[test]
    fn every_icon_comes_with_the_build() {
        let own: Value = serde_json::from_slice(BUILT_IN).unwrap();
        for p in own["packages"].as_array().unwrap() { let i = p["icon"].as_str().unwrap(); let b = std::fs::read(format!("../setup/catalog/{i}.webp")).unwrap_or_else(|_| panic!("no icon of {}", p["id"])); assert_eq!(hash(&b), i); }
        for bad in ["", "../../x", &"A".repeat(64), &"a/".repeat(32)] { assert!(picture(bad).is_none()); }
    }
}
