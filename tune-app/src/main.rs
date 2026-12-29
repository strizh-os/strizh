//! What the person may choose about our Windows: step by step at the first sign-in (--first), as plain settings later.
//! Everything here is theirs alone and needs no administrator.
#![windows_subsystem = "windows"]
mod catalog;
mod face;
mod frame;
mod front;
mod guard;
mod made;
mod pages;
mod panel;
mod pins;
mod seal;
mod shop;
mod tell;
mod update;
mod view;

use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};
use windows::{
    core::{w, Owned, HSTRING, PCWSTR},
    Win32::{
        Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
        Networking::NetworkListManager::{INetworkListManager, NetworkListManager},
        System::{
            Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED},
            Registry::{RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_DWORD, REG_SZ, RRF_RT_ANY},
            SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::CreateMutexW,
        },
        UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow, ShowWindow, SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SW_RESTORE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS},
    },
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// What `weak.ps1` remembers of the settings it changed, for the person; the rest is under the computer.
const WEAK: &str = r"Software\Strizh\Weak";
const NO_WINDOW: u32 = 0x0800_0000;

fn folder(name: &str) -> PathBuf { PathBuf::from(std::env::var_os(name).unwrap_or_default()) }
fn smooth() -> PathBuf { folder("LOCALAPPDATA").join(r"Programs\Smooth\smooth.exe") }
fn smooth_config() -> PathBuf { folder("LOCALAPPDATA").join(r"Smooth\config.toml") }
fn snip() -> PathBuf { folder("ProgramFiles").join(r"HyperSnip\hypersnip.exe") }

fn there(key: &str, name: &str) -> bool { unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), RRF_RT_ANY, None, None, None) }.is_ok() }
fn number(root: HKEY, key: &str, name: &str) -> Option<u32> {
    let (mut v, mut size) = (0u32, 4u32);
    unsafe { RegGetValueW(root, &HSTRING::from(key), &HSTRING::from(name), RRF_RT_ANY, None, Some(&mut v as *mut _ as _), Some(&mut size)) }.is_ok().then_some(v)
}
fn text(key: &str, name: &str) -> Option<String> {
    let (mut v, mut size) = ([0u16; 1024], 2048u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), RRF_RT_ANY, None, Some(v.as_mut_ptr() as _), Some(&mut size)) }.is_ok().then(|| String::from_utf16_lossy(&v[..(size as usize / 2).min(1024)]).trim_end_matches('\0').into())
}
fn put_text(key: &str, name: &str, v: &str) {
    let v = HSTRING::from(v);
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_SZ.0, Some(v.as_ptr() as _), (v.len() as u32 + 1) * 2) };
}
fn put_number(key: &str, name: &str, v: u32) { let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_DWORD.0, Some(&v as *const _ as _), 4) }; }
fn drop_value(key: &str, name: &str) { let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name)) }; }

fn animated() -> bool {
    let mut on = 1i32;
    let _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    on != 0
}
fn memory() -> f64 {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let _ = unsafe { GlobalMemoryStatusEx(&mut m) };
    m.ullTotalPhys as f64 / (1u64 << 30) as f64
}
/// Everything of ours, with the scripts that put it in place. Only administrators write here.
fn home() -> PathBuf { folder("ProgramFiles").join(r"Strizh\setup") }
/// The version of all of it together.
fn ours() -> String { std::fs::read_to_string(home().join("version.txt")).unwrap_or_default().trim().to_string() }
fn powershell() -> PathBuf { folder("SystemRoot").join(r"System32\WindowsPowerShell\v1.0\powershell.exe") }
fn online() -> bool {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance::<_, INetworkListManager>(&NetworkListManager, None, CLSCTX_ALL).and_then(|n| n.IsConnectedToInternet()).map(|b| b.as_bool()).unwrap_or(false)
    }
}

/// Ours there means our look, see `setup\look.ps1`.
const BIN_ICON: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\DefaultIcon";
fn state(done: Option<&str>) -> String {
    let config = std::fs::read_to_string(smooth_config()).unwrap_or_default();
    serde_json::json!({
        "done": done,
        "bar": there(RUN, "Smooth"),
        "barDown": there(RUN, "Smooth") && guard::bar().is_none(),
        "animations": animated(),
        "look": text(BIN_ICON, "").is_some_and(|i| i.contains("Strizh")),
        "folders": guard::folders_ours(),
        "weak": there(WEAK, "on"),
        "ask": pins::has(&config, pins::ASK),
        "files": pins::has(&config, pins::FILES),
        "snip": there(RUN, "HyperSnip"),
        "have": { "bar": smooth().exists(), "snip": snip().exists(), "files": folder("LOCALAPPDATA").join(r"rustyfiles\rustyfiles.exe").exists(), "folders": guard::files().exists(), "ask": folder("ProgramFiles").join(r"Ask\ask.exe").exists() },
        "memory": memory().ceil(),
        "threads": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
        "online": online(),
        // Smart App Control: 0 off, 1 on, 2 Windows is still deciding.
        "guard": number(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\CI\Policy", "VerifiedAndReputablePolicyState").unwrap_or(0),
    }).to_string()
}

/// Smooth reads its file when it starts and writes it when it likes, so it is changed while Smooth is away.
fn with_bar_away(change: impl FnOnce()) {
    let on = there(RUN, "Smooth");
    if on { let _ = Command::new(smooth()).arg("--quit").status(); }
    change();
    if on { let _ = Command::new(smooth()).spawn(); }
}

fn set(key: &str, on: bool) {
    match key {
        "bar" if on => { put_text(RUN, "Smooth", &format!("\"{}\"", smooth().display())); let _ = Command::new(smooth()).spawn(); }
        "bar" => { drop_value(RUN, "Smooth"); let _ = Command::new(smooth()).arg("--quit").status(); }
        "folders" => if on { guard::take_folders() } else { guard::free_folders() },
        "animations" | "look" => {
            let mut c = Command::new(powershell());
            c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(home().join(format!("{key}.ps1")));
            if !on { c.arg("-Off"); }
            let _ = c.creation_flags(NO_WINDOW).status();
        }
        "weak" => {
            let script = home().join("weak.ps1");
            let off = if on { "" } else { " -Off" };
            // Services belong to the computer, so Windows asks for permission first. Without it nothing changes.
            let ask = format!("try{{ exit (Start-Process \"$PSHOME\\powershell.exe\" -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"{}\" -Machine{off}').ExitCode }}catch{{ exit 1 }}", script.display());
            if Command::new(powershell()).args(["-NoProfile", "-Command", &ask]).creation_flags(NO_WINDOW).status().is_ok_and(|s| s.success()) {
                let mut c = Command::new(powershell());
                c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(script);
                if !on { c.arg("-Off"); }
                let _ = c.creation_flags(NO_WINDOW).status();
            }
        }
        "ask" | "files" => with_bar_away(|| {
            let id = if key == "ask" { pins::ASK } else { pins::FILES };
            if let Ok(t) = std::fs::read_to_string(smooth_config()) { let _ = std::fs::write(smooth_config(), pins::set(&t, id, on)); }
        }),
        "snip" => {
            // Without ours the key does what it always did, puts the whole screen on the clipboard: the Snipping Tool is not in the build.
            put_number(r"Control Panel\Keyboard", "PrintScreenKeyForSnippingEnabled", 0);
            if on {
                put_text(RUN, "HyperSnip", &format!("\"{}\" --resident", snip().display()));
                let _ = Command::new(snip()).arg("--resident").spawn();
            } else {
                drop_value(RUN, "HyperSnip");
                let _ = Command::new("taskkill.exe").args(["/f", "/im", "hypersnip.exe"]).creation_flags(NO_WINDOW).status();
            }
        }
        _ => {}
    }
}

/// Which page of the settings to start with.
fn part(name: &str) -> Option<&'static str> { Some(match name { "look" => "Вид", "programs" => "Программы", "fresh" => "Обновление", _ => return None }) }
/// The page may open only these.
fn place(name: &str) -> Option<&'static str> {
    Some(match name {
        "network" => "ms-settings:network-status",
        "pdf" => "ms-settings:defaultapps?registeredAppMachine=Strizh%20SumatraPDF",
        "photos" => "ms-settings:defaultapps?registeredAppMachine=Strizh%20ViewRS",
        "updates" => "ms-settings:windowsupdate",
        "guard" => "windowsdefender://smartapp/",
        "scale" => "ms-settings:display",
        "sound" => "ms-settings:sound",
        "bluetooth" => "ms-settings:bluetooth",
        "printers" => "ms-settings:printers",
        "apps" => "ms-settings:appsfeatures",
        "power" => "ms-settings:powersleep",
        "accounts" => "ms-settings:yourinfo",
        "language" => "ms-settings:regionlanguage",
        "time" => "ms-settings:dateandtime",
        "storage" => "ms-settings:storagesense",
        "windows" => "ms-settings:",
        "browser" => "ms-settings:defaultapps",
        _ => return None,
    })
}

/// How long the window takes to come, on the test machine only.
#[cfg(feature = "lab")]
fn mark(what: &str) { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("strizh-time.log")) { let _ = writeln!(f, "{} {what}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()); } }
#[cfg(not(feature = "lab"))]
fn mark(_: &str) {}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--guard") => { guard::name_files(); guard::watch(); guard::warm(); return; }
        Some("--alive") => return,
        Some("--prepare") => { panel::prepare(); return; }
        Some("--news") => { tell::news(); return; }
        Some("--label") => { let a: Vec<_> = std::env::args().skip(2).collect(); std::process::exit(if a.len() == 2 && tell::label(&a[0], &a[1]).is_ok() { 0 } else { 1 }) }
        Some(a @ ("--update" | "--repair" | "--back")) => std::process::exit(update::run(&a[2..])),
        _ => {}
    }
    // The catalogue is a window of its own, with its own shortcut.
    let picks = std::env::args().find_map(|a| a.strip_prefix("--catalog").map(|p| p.trim_start_matches('=').to_string()));
    let guide = std::env::args().any(|a| a == "--guide");
    let (title, name): (PCWSTR, PCWSTR) = if picks.is_some() { (w!("Каталог"), w!("Local\\Strizh.Catalog")) } else if guide { (w!("Справка"), w!("Local\\Strizh.Guide")) } else { (w!("Настройки"), w!("Local\\Strizh.Tune")) };
    tell::name(if picks.is_some() { tell::CATALOG } else if guide { tell::GUIDE } else { tell::TUNE });
    let one = unsafe { CreateMutexW(None, false, name) }.ok().map(|h| unsafe { Owned::new(h) });
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if let Ok(h) = unsafe { FindWindowW(None, title) } { unsafe { let _ = ShowWindow(h, SW_RESTORE); let _ = SetForegroundWindow(h); } }
        return;
    }
    mark("start");
    let end = match picks {
        Some(p) => catalog::run(p.split(',').filter(|p| !p.is_empty()).map(String::from).collect()),
        None => panel::run(guide, std::env::args().any(|a| a == "--first"), std::env::args().find_map(|a| part(a.strip_prefix("--part=")?)).unwrap_or(""), one),
    };
    if let Err(e) = end { let _ = std::fs::write(folder("LOCALAPPDATA").join(r"Strizh\window.log"), e.to_string()); }
}
