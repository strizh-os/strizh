//! New versions of everything that is ours, as one: programs, scripts and pictures lie in `Strizh\setup` with one version number.
//! An update puts a new folder there and keeps the one before as `back`; machine.ps1 of a folder puts what is in it in place.
//! So updating, going back and repairing are the same act with another folder.
//!
//! The part that changes the computer runs as administrator. It fetches and checks everything itself and takes nothing from the person's side.
use crate::{folder, home, ours, powershell, put_text, seal::{self, version, Age, KEYS}, smooth, text, there, NO_WINDOW, RUN};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[cfg(not(feature = "lab"))]
const NEWS: &str = "https://raw.githubusercontent.com/strizh-os/catalog/main/list/system.json";
/// The files themselves are only taken from our own releases, whatever the news say.
#[cfg(not(feature = "lab"))]
const FROM: &str = "https://github.com/strizh-os/";
#[cfg(feature = "lab")]
const NEWS: &str = "file:///C:/strizh-lab/system.json";
#[cfg(feature = "lab")]
const FROM: &str = "file:///C:/strizh-lab/";
const LARGEST: u64 = 1 << 30;
const STATE: &str = r"Software\Strizh";

/// What the administrator's part answers with.
pub const DONE: i32 = 0;
const REFUSED: i32 = 1;
const NO_NET: i32 = 10;
const NOT_OURS: i32 = 11;
const NO_ROOM: i32 = 12;
const WENT_BACK: i32 = 13;
const NOTHING: i32 = 14;
const BUSY: i32 = 15;

#[derive(Debug, PartialEq)]
pub struct New { version: String, url: String, size: u64, sum: String, notes: Vec<String> }

fn read(v: &Value) -> Option<New> {
    let s = |k: &str| v[k].as_str().map(String::from);
    let n = New { version: s("version")?, url: s("url")?, size: v["size"].as_u64()?, sum: s("sha256")?, notes: v["notes"].as_array()?.iter().filter_map(|n| n.as_str().map(String::from)).collect() };
    let number = !n.version.is_empty() && n.version.split('.').all(|p| !p.is_empty() && p.len() < 6 && p.bytes().all(|b| b.is_ascii_digit()));
    (v["format"] == 1 && number && file_of_ours(&n.url, FROM, n.size, &n.sum)).then_some(n)
}
/// A file from our own releases, with what it has to be.
pub fn file_of_ours(url: &str, from: &str, size: u64, sum: &str) -> bool {
    let hex = sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let place = url.starts_with(from) && !url.contains("..") && url.bytes().all(|b| b.is_ascii_alphanumeric() || b"/:.-_".contains(&b));
    hex && place && (1..=LARGEST).contains(&size)
}

fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command { let mut c = Command::new(program); c.creation_flags(NO_WINDOW).stdin(Stdio::null()); c }
fn system(name: &str) -> PathBuf { folder("SystemRoot").join("System32").join(name) }
fn base() -> PathBuf { folder("ProgramFiles").join("Strizh") }
fn news(least: Age) -> Result<(Age, New), i32> {
    let (data, sig) = (crate::shop::fetch(NEWS).ok_or(NO_NET)?, crate::shop::fetch(&format!("{NEWS}.sig")).ok_or(NO_NET)?);
    let (age, v) = seal::open(&data, &String::from_utf8_lossy(&sig), &KEYS, Some("system"), least).ok_or(NOT_OURS)?;
    Ok((age, read(&v).ok_or(NOT_OURS)?))
}

// The person's side.

/// What the settings page shows. `None` in `new`: nothing newer, or no way to know.
pub fn look() -> Value {
    let new = news((0, 0)).ok().map(|n| n.1).filter(|n| version(&n.version) > version(&ours()));
    json!({ "ours": ours(), "new": new.map(|n| json!({ "version": n.version, "notes": n.notes, "size": n.size / 1_000_000 })), "back": previous(), "unfinished": unfinished() })
}
fn previous() -> Option<String> { std::fs::read_to_string(base().join(r"back\version.txt")).ok().map(|v| v.trim().into()) }
/// The power went away in the middle.
pub fn unfinished() -> bool { base().join("unfinished").exists() || !home().join("machine.ps1").exists() }

/// Asks Windows for permission, waits, then brings what the person has of their own up to date.
pub fn act(what: &str) -> Result<(), &'static str> {
    let Ok(exe) = std::env::current_exe() else { return Err("Не нашёл сам себя") };
    let ask = format!("try{{ exit (Start-Process '{}' -Verb RunAs -Wait -PassThru -ArgumentList '--{what}').ExitCode }}catch{{ exit {REFUSED} }}", exe.display().to_string().replace('\'', "''"));
    let code = quiet(powershell()).args(["-NoProfile", "-Command", &ask]).status().ok().and_then(|s| s.code()).unwrap_or(-1);
    if code == DONE { settle(); }
    match code {
        DONE => Ok(()),
        REFUSED => Err("Без разрешения Windows ничего не изменилось"),
        NO_NET => Err("Не получилось скачать. Проверьте интернет и попробуйте ещё раз"),
        NOT_OURS => Err("Скачанное не прошло проверку, поэтому ничего не изменилось. Попробуйте позже"),
        NO_ROOM => Err("На диске мало места. Освободите 2 ГБ и попробуйте ещё раз"),
        WENT_BACK => Err("Новая версия не встала, поэтому всё вернулось к прежней"),
        NOTHING => Err("Уже стоит самая новая версия"),
        BUSY => Err("Обновление уже идёт"),
        _ => Err("Не получилось. Попробуйте «Починить»"),
    }
}

/// Smooth and the add-on for clouds live in the person's own folder, so each person's are brought up to date in their own session.
pub fn settle() {
    let now = ours();
    if now.is_empty() || text(STATE, "version").as_deref() == Some(&now) { return; }
    let (mine, new) = (smooth(), home().join(r"programs\smooth.exe"));
    if mine.exists() && new.exists() && !same(&mine, &new) {
        let on = there(RUN, "Smooth");
        if on { let _ = Command::new(&mine).arg("--quit").status(); }
        // The guard puts this one back if the new one does not stay up.
        let before = before();
        let _ = std::fs::remove_file(&before);
        if std::fs::rename(&mine, &before).is_ok() && std::fs::copy(&new, &mine).is_err() { let _ = std::fs::rename(&before, &mine); }
        if on { let _ = Command::new(&mine).spawn(); }
    }
    let _ = cloud(&folder("LOCALAPPDATA").join(r"rustyfiles-addons\hyperdrive"), &home().join(r"programs\hyperdrive"));
    put_text(STATE, "version", &now);
}
pub fn before() -> PathBuf { smooth().with_file_name("smooth.before.exe") }
pub fn cloud(to: &Path, from: &Path) -> io::Result<()> {
    let sheet = to.join("installed.json");
    // Not there: this person has thrown it out.
    let old: Value = serde_json::from_slice(&std::fs::read(&sheet)?).unwrap_or_default();
    let Some(new) = std::fs::read_dir(from)?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).max_by_key(|n| version(n)) else { return Ok(()) };
    if version(&new) <= version(old["version"].as_str().unwrap_or("")) { return Ok(()); }
    std::fs::create_dir_all(to.join(&new))?;
    std::fs::copy(from.join(&new).join("rclone.exe"), to.join(&new).join("rclone.exe"))?;
    std::fs::write(&sheet, json!({ "version": new, "exe": "rclone.exe" }).to_string())
}
fn same(a: &Path, b: &Path) -> bool { sum(a).is_ok_and(|a| sum(b).is_ok_and(|b| a == b)) }
pub fn sum(p: &Path) -> io::Result<String> {
    let (mut f, mut h, mut b) = (std::fs::File::open(p)?, Sha256::new(), vec![0; 1 << 20]);
    loop { let n = f.read(&mut b)?; if n == 0 { break; } h.update(&b[..n]); }
    Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect())
}

// The administrator's side.

/// `--update`, `--repair` and `--back`.
pub fn run(what: &str) -> i32 {
    let _one = unsafe { windows::Win32::System::Threading::CreateMutexW(None, false, windows::core::w!("Global\\Strizh.Update")) };
    if unsafe { windows::Win32::Foundation::GetLastError() } == windows::Win32::Foundation::ERROR_ALREADY_EXISTS { return BUSY; }
    // An update that was cut off between two renames.
    if !home().exists() && base().join("back").exists() { let _ = std::fs::rename(base().join("back"), home()); }
    // What an update that was cut off had brought so far.
    if home().exists() { let _ = std::fs::remove_file(base().join("next.zip")); for d in ["next", "aside"] { let _ = std::fs::remove_dir_all(base().join(d)); } sweep(&base()); }
    let code = match what {
        "update" => bring(false),
        "back" => if previous().is_some() && mend(&base().join("back"), &home()).is_empty() { put(&mut |b| turn(b, "back")) } else { NOTHING },
        // Whole files only need to be put in place again. Others come anew.
        _ => if mend(&home(), &base().join("back")).is_empty() { if apply() { DONE } else { WENT_BACK } } else { bring(true) },
    };
    if code == DONE { let _ = std::fs::remove_file(base().join("unfinished")); }
    say(&format!("{what}: {code}, now {}", ours()));
    code
}
fn say(line: &str) { use io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(base().join("update.log")) { let _ = writeln!(f, "{line}"); } }

fn bring(again: bool) -> i32 {
    let seen = base().join("seen.json");
    let least = std::fs::read(&seen).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or((0, 0));
    let (age, n) = match news(least) { Ok(n) => n, Err(e) => return e };
    let (now, new) = (version(&ours()), version(&n.version));
    if new < now || new == now && !again { return NOTHING; }
    let (zip, next) = (base().join("next.zip"), base().join("next"));
    let clean = || { let _ = std::fs::remove_file(&zip); let _ = std::fs::remove_dir_all(&next); };
    clean();
    // Packed, unpacked, and some air.
    if free(&base()).is_some_and(|f| f < n.size * 3 + (300 << 20)) { return NO_ROOM; }
    let ok = quiet(system("curl.exe")).args(["-fsSL", "--proto", crate::shop::WAY, "--retry", "3", "--speed-limit", "1000", "--speed-time", "60", "--max-filesize", &n.size.to_string(), "-o"]).arg(&zip).arg(&n.url).status().is_ok_and(|s| s.success());
    if !ok { clean(); return NO_NET; }
    if std::fs::metadata(&zip).map(|m| m.len()).ok() != Some(n.size) || sum(&zip).ok().as_deref() != Some(&n.sum) { clean(); return NOT_OURS; }
    let _ = std::fs::create_dir_all(&next);
    let ok = quiet(system("tar.exe")).arg("-xf").arg(&zip).arg("-C").arg(&next).status().is_ok_and(|s| s.success());
    let _ = std::fs::remove_file(&zip);
    // Updates come without it. What is here already stays for the next new user, if Defender let it be.
    if !next.join(MAY_BE_TAKEN).exists() { let _ = std::fs::hard_link(home().join(MAY_BE_TAKEN), next.join(MAY_BE_TAKEN)); }
    let bad = damaged(&next);
    let whole = ok && std::fs::read_to_string(next.join("version.txt")).is_ok_and(|v| version(&v) == new) && next.join("machine.ps1").exists() && bad.is_empty();
    if !whole { say(&format!("unpacked {ok}, not as listed: {bad:?}")); clean(); return NOT_OURS; }
    flush();
    // What is damaged is thrown away and does not become the version before.
    let code = put(&mut |b| if again { replace(b) } else { turn(b, "next") });
    clean();
    if code == DONE { let _ = std::fs::write(&seen, json!(age).to_string()); }
    code
}

/// Turns the folders, puts what is there now in place, and turns them back if that fails.
fn put(turn_: &mut dyn FnMut(&Path) -> io::Result<()>) -> i32 {
    let b = base();
    let _ = std::fs::write(b.join("unfinished"), "");
    if turn_(&b).is_err() { let _ = std::fs::remove_file(b.join("unfinished")); return -1; }
    if apply() { return DONE; }
    let _ = turn(&b, "back");
    let whole = apply();
    // Not to be offered as the version before.
    let _ = std::fs::remove_dir_all(b.join("back"));
    if whole { let _ = std::fs::remove_file(b.join("unfinished")); }
    WENT_BACK
}
/// `from` becomes `setup`, and `setup` becomes `back`.
fn turn(base: &Path, from: &str) -> io::Result<()> {
    let (setup, back, aside) = (base.join("setup"), base.join("back"), base.join("aside"));
    let _ = std::fs::remove_dir_all(&aside);
    std::fs::rename(base.join(from), &aside)?;
    // A program that is still running from two versions ago cannot be deleted. It is moved out of the way and goes next time.
    if back.exists() { std::fs::rename(&back, unused(base)).inspect_err(|_| drop(std::fs::rename(&aside, base.join(from))))?; }
    std::fs::rename(&setup, &back).inspect_err(|_| drop(std::fs::rename(&aside, base.join(from))))?;
    std::fs::rename(&aside, &setup).inspect_err(|_| drop(std::fs::rename(&back, &setup)))?;
    sweep(base);
    Ok(())
}
/// `next` becomes `setup`, and `back` stays.
fn replace(base: &Path) -> io::Result<()> {
    let (setup, next, old) = (base.join("setup"), base.join("next"), unused(base));
    if !next.exists() { return Err(io::ErrorKind::NotFound.into()); }
    std::fs::rename(&setup, &old)?;
    std::fs::rename(&next, &setup).inspect_err(|_| drop(std::fs::rename(&old, &setup)))?;
    sweep(base);
    Ok(())
}
fn unused(base: &Path) -> PathBuf { (0..).map(|n| base.join(format!("old{n}"))).find(|p| !p.exists()).unwrap() }
fn sweep(base: &Path) {
    for d in std::fs::read_dir(base).into_iter().flatten().flatten().filter(|d| d.file_name().to_string_lossy().strip_prefix("old").is_some_and(|n| n.parse::<u32>().is_ok())) { let _ = std::fs::remove_dir_all(d.path()); }
}
fn apply() -> bool {
    let script = quiet(powershell()).args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(home().join("machine.ps1")).arg("-Again").status().is_ok_and(|s| s.success());
    // The program that repairs has to work above all.
    script && quiet(folder("ProgramFiles").join(r"Tune\tune.exe")).arg("--alive").status().is_ok_and(|s| s.success())
}
/// Defender at times takes the installer of «Файлы» for a trojan, as it does with new unsigned installers. What it decides stands:
/// the file is not brought back or kept from it, and everything else is updated without it. Changed is another matter than taken away.
const MAY_BE_TAKEN: &str = r"programs\rustyfiles-setup.exe";
/// Files that are not what files.txt says: «hash  path» in each line.
fn damaged(dir: &Path) -> Vec<String> {
    let Ok(list) = std::fs::read_to_string(dir.join("files.txt")) else { return vec!["files.txt".into()] };
    list.lines().filter_map(|l| l.split_once("  ")).filter(|(s, f)| match sum(&dir.join(f)) { Ok(now) => now != *s, Err(_) => *f != MAY_BE_TAKEN }).map(|(_, f)| f.into()).collect()
}
/// Takes what is damaged from the version before, where most files are the same. Says what is still damaged.
fn mend(dir: &Path, other: &Path) -> Vec<String> {
    let bad = damaged(dir);
    if bad.is_empty() { return bad; }
    say(&format!("damaged: {bad:?}"));
    let Ok(list) = std::fs::read_to_string(dir.join("files.txt")) else { return bad };
    for (s, f) in list.lines().filter_map(|l| l.split_once("  ")).filter(|(_, f)| bad.iter().any(|b| b == f)) {
        if sum(&other.join(f)).ok().as_deref() != Some(s) { continue; }
        let to = dir.join(f);
        let _ = to.parent().map(std::fs::create_dir_all);
        // Not over the old one: a program in use shares it.
        let _ = std::fs::remove_file(&to);
        let _ = std::fs::copy(other.join(f), to);
    }
    damaged(dir)
}
/// Everything written so far reaches the disk now. Otherwise files written just before the power goes are left empty.
fn flush() {
    let disk = format!(r"\\.\{}", folder("SystemDrive").display());
    if let Ok(f) = std::fs::OpenOptions::new().read(true).write(true).open(disk) { let _ = f.sync_all(); }
}
fn free(dir: &Path) -> Option<u64> {
    let mut n = 0;
    unsafe { windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(&windows::core::HSTRING::from(dir), Some(&mut n), None, None) }.ok().map(|_| n)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sheet() -> Value { json!({ "format": 1, "kind": "system", "serial": 1, "version": "1.2.0", "url": "https://github.com/strizh-os/strizh/releases/download/1.2.0/strizh.zip", "size": 5, "sha256": "a".repeat(64), "notes": ["Быстрее"] }) }
    #[test]
    fn news_must_make_sense() {
        assert_eq!(read(&sheet()).unwrap().version, "1.2.0");
        for (k, v) in [("url", json!("https://github.com/other/x.zip")), ("url", json!("https://github.com/strizh-os/../other/x.zip")), ("url", json!("https://github.com/strizh-os/a -o b")), ("version", json!("1..2")), ("version", json!("1.2;x")), ("sha256", json!("A".repeat(64))), ("size", json!(0)), ("size", json!(LARGEST + 1)), ("format", json!(2))] {
            let mut s = sheet(); s[k] = v; assert_eq!(read(&s), None, "{k}");
        }
    }
    struct Dir(PathBuf);
    impl Dir { fn new(n: &str) -> Dir { let d = std::env::temp_dir().join(format!("strizh-test-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); Dir(d) } fn put(&self, f: &str, t: &str) { let p = self.0.join(f); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, t).unwrap(); } fn get(&self, f: &str) -> Option<String> { std::fs::read_to_string(self.0.join(f)).ok() } }
    impl Drop for Dir { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    #[test]
    fn folders_turn_there_and_back() {
        let d = Dir::new("turn");
        d.put("setup/v", "2"); d.put("back/v", "1"); d.put("next/v", "3");
        turn(&d.0, "next").unwrap();
        assert_eq!((d.get("setup/v").as_deref(), d.get("back/v").as_deref(), d.get("next/v")), (Some("3"), Some("2"), None));
        turn(&d.0, "back").unwrap();
        assert_eq!((d.get("setup/v").as_deref(), d.get("back/v").as_deref()), (Some("2"), Some("3")));
        assert!(turn(&d.0, "next").is_err());
        assert!(!d.0.join("old0").exists(), "nothing piles up");
        assert_eq!(d.get("setup/v").as_deref(), Some("2"), "nothing to turn to, nothing lost");
    }
    #[test]
    fn repairing_keeps_the_version_before() {
        let d = Dir::new("replace");
        d.put("setup/v", "broken"); d.put("back/v", "1");
        assert!(replace(&d.0).is_err());
        assert_eq!(d.get("setup/v").as_deref(), Some("broken"), "nothing to put there, nothing lost");
        d.put("next/v", "2");
        replace(&d.0).unwrap();
        assert_eq!((d.get("setup/v").as_deref(), d.get("back/v").as_deref(), d.get("next/v")), (Some("2"), Some("1"), None));
        assert!(!d.0.join("old0").exists());
    }
    #[test]
    fn a_changed_file_is_noticed() {
        let d = Dir::new("whole");
        d.put("a b.txt", "abc"); d.put("sub/c", "");
        d.put("files.txt", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  a b.txt\r\ne3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  sub\\c\r\n");
        assert!(damaged(&d.0).is_empty());
        d.put("a b.txt", "abd"); assert_eq!(damaged(&d.0), ["a b.txt"]);
        let t = Dir::new("taken");
        t.put("files.txt", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  programs\\rustyfiles-setup.exe\n");
        assert!(damaged(&t.0).is_empty(), "Defender took it");
        t.put("programs/rustyfiles-setup.exe", "abd"); assert_eq!(damaged(&t.0).len(), 1, "somebody changed it");
        assert_eq!(damaged(&d.0.join("sub")), ["files.txt"]);
        d.put("before/a b.txt", "abd"); assert_eq!(mend(&d.0, &d.0.join("before")), ["a b.txt"], "damaged there too");
        d.put("before/a b.txt", "abc"); assert!(mend(&d.0, &d.0.join("before")).is_empty());
        assert_eq!(d.get("a b.txt").as_deref(), Some("abc"));
    }
    #[test]
    fn the_add_on_only_goes_forward() {
        let d = Dir::new("cloud");
        d.put("new/1.10.0/rclone.exe", "new"); d.put("mine/installed.json", r#"{"version":"1.9.0","exe":"rclone.exe"}"#);
        cloud(&d.0.join("mine"), &d.0.join("new")).unwrap();
        assert_eq!(d.get("mine/1.10.0/rclone.exe").as_deref(), Some("new"));
        d.put("mine/installed.json", r#"{"version":"2.0.0","exe":"rclone.exe"}"#);
        cloud(&d.0.join("mine"), &d.0.join("new")).unwrap();
        assert!(d.get("mine/installed.json").unwrap().contains("2.0.0"));
        assert!(cloud(&d.0.join("none"), &d.0.join("new")).is_err() && !d.0.join("none").exists(), "thrown out stays out");
    }
}
