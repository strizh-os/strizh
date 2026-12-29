//! Runs at every sign-in for a minute or so. Smooth hides Windows' taskbar, and Windows remembers that:
//! if an update breaks Smooth so that it does not start, there would be no taskbar at all.
use std::{process::Command, thread::sleep, time::Duration};
use windows::{
    core::{w, HSTRING},
    Win32::{
        Foundation::{CloseHandle, LPARAM},
        System::{
            Registry::{RegDeleteTreeW, HKEY_CURRENT_USER},
            Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS},
            Diagnostics::Debug::{SetErrorMode, SEM_FAILCRITICALERRORS},
            RemoteDesktop::ProcessIdToSessionId,
            SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::{CREATE_DEFAULT_ERROR_MODE, GetCurrentProcessId, GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN},
        },
        UI::{
            Shell::{SHAppBarMessage, ABM_SETSTATE, ABS_ALWAYSONTOP, APPBARDATA},
            WindowsAndMessaging::{FindWindowW, ShowWindow, SW_SHOWNA},
        },
    },
};

const STEP: u64 = 3;

fn session(pid: u32) -> Option<u32> { let mut s = 0; unsafe { ProcessIdToSessionId(pid, &mut s) }.ok().map(|_| s) }

/// Programs of this name that this person runs, each with the one that started it.
fn all(exe: &str) -> Vec<(u32, u32)> {
    let mut all = vec![];
    unsafe {
        let mine = session(GetCurrentProcessId());
        let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return all };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(list, &mut e).is_ok();
        while more {
            let name = String::from_utf16_lossy(&e.szExeFile);
            // What follows the first zero is left from longer names.
            if name.split('\0').next().is_some_and(|n| n.eq_ignore_ascii_case(exe)) && session(e.th32ProcessID) == mine { all.push((e.th32ProcessID, e.th32ParentProcessID)); }
            more = Process32NextW(list, &mut e).is_ok();
        }
        let _ = CloseHandle(list);
    }
    all
}
pub fn runs(exe: &str) -> bool { !all(exe).is_empty() }
/// The bar of this person. Smooth's own watcher is a second process of the same name, started by the first.
pub fn bar() -> Option<u32> { main_of(&all("smooth.exe")) }
fn main_of(all: &[(u32, u32)]) -> Option<u32> { all.iter().find(|(_, parent)| !all.iter().any(|(pid, _)| pid == parent)).map(|p| p.0) }

/// Whether the bar stayed up: the same process for `calm` seconds, within `limit` seconds.
fn settled(calm: u64, limit: u64, mut now: impl FnMut() -> Option<u32>) -> bool {
    let (mut last, mut same) = (None, 0);
    for _ in 0..limit / STEP {
        let pid = now();
        same = if pid.is_some() && pid == last { same + STEP } else { 0 };
        if same >= calm { return true; }
        last = pid;
    }
    false
}

fn give_back() {
    unsafe {
        let Ok(tray) = FindWindowW(w!("Shell_TrayWnd"), None) else { return };
        let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: tray, lParam: LPARAM(ABS_ALWAYSONTOP as isize), ..Default::default() };
        SHAppBarMessage(ABM_SETSTATE, &mut d);
        let _ = ShowWindow(tray, SW_SHOWNA);
    }
}

/// Folders, This PC and the bin open in «Файлы». Without it they would not open at all, so Windows gets them back.
const OPEN: [(&str, &str); 5] = [(r"Folder\shell\open", "%1"), (r"Folder\shell\explore", "%1"), (r"CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow", ""), (r"CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\shell\open", "shell:RecycleBinFolder"), (r"CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\shell\open", "shell:MyComputerFolder")];
pub fn files() -> std::path::PathBuf { crate::folder("LOCALAPPDATA").join(r"rustyfiles\current\rustyfiles.exe") }
pub fn folders_ours() -> bool { crate::text(&format!(r"Software\Classes\{}\command", OPEN[0].0), "").is_some_and(|c| c.contains("rustyfiles.exe")) }
/// The same values its own switch writes, and `setup\user.ps1`.
pub fn take_folders() {
    let x = files();
    if !x.exists() { return; }
    for (k, what) in OPEN {
        let k = format!(r"Software\Classes\{k}\command");
        crate::put_text(&k, "", &if what.is_empty() { format!("\"{}\"", x.display()) } else { format!("\"{}\" \"{what}\"", x.display()) });
        crate::put_text(&k, "DelegateExecute", "");
    }
}
pub fn free_folders() {
    for (k, _) in OPEN {
        let k = format!(r"Software\Classes\{k}");
        // Only what points at it: another file manager may have taken the place.
        if crate::text(&format!(r"{k}\command"), "").is_some_and(|c| c.contains("rustyfiles.exe")) { let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(k)) }; }
    }
}

/// Its updates bring back a shortcut with their own name and picture.
pub fn name_files() {
    let menu = crate::folder("APPDATA").join(r"Microsoft\Windows\Start Menu\Programs");
    let (theirs, ours) = (menu.join("rustyfiles.lnk"), menu.join("Файлы.lnk"));
    let icon = crate::folder("ProgramFiles").join(r"Strizh\icons\files.ico");
    if files().exists() && theirs.exists() && std::fs::rename(&theirs, &ours).is_ok() && icon.exists() { let _ = crate::tell::picture(&ours, &icon); }
}

/// What a window of ours reads from the disk first. On a hard disk that is 14 seconds, and half a second once it is in memory.
const ENGINE: [&str; 9] = ["msedge.dll", "msedgewebview2.exe", "msedge_elf.dll", "icudtl.dat", "resources.pak", "v8_context_snapshot.bin", r"Locales\ru.pak", r"EBWebView\x64\EmbeddedBrowserWebView.dll", "libGLESv2.dll"];
fn newest(names: impl Iterator<Item = String>) -> Option<String> {
    names.filter_map(|n| Some((n.split('.').map(|p| p.parse().ok()).collect::<Option<Vec<u32>>>()?, n))).max().map(|n| n.1)
}
fn free() -> u64 {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let _ = unsafe { GlobalMemoryStatusEx(&mut m) };
    m.ullAvailPhys >> 20
}
/// Whether «Спросить» or «Музыка» was open in the last week: the engine writes this file every time.
fn used(home: &std::path::Path) -> bool {
    ["Ask", "StrizhMusic"].iter().any(|d| {
        let web = if *d == "Ask" { home.join(d).join("web") } else { home.join(d) };
        std::fs::metadata(web.join(r"EBWebView\Local State")).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e < Duration::from_secs(7 * 24 * 3600)))
    })
}
/// Reads the engine of «Спросить» and «Музыка», so that the first of them opens sooner: on a hard disk in 7 seconds instead of 14.
/// These are 400 MB, a third of all that is read at the start, so only for those who use them, and when the start is over.
/// Windows lets everything else at the disk first and takes this memory back as soon as somebody needs it. Nothing stays running.
pub fn warm() {
    use std::io::Read;
    if !used(&crate::folder("LOCALAPPDATA")) { return; }
    sleep(Duration::from_secs(120));
    let home = crate::folder("ProgramFiles(x86)").join(r"Microsoft\EdgeWebView\Application");
    let Some(v) = std::fs::read_dir(&home).ok().and_then(|d| newest(d.flatten().filter_map(|f| f.file_name().into_string().ok()))) else { return };
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
    let mut piece = vec![0u8; 1 << 20];
    for f in ENGINE {
        let Ok(mut f) = std::fs::File::open(home.join(&v).join(f)) else { continue };
        // Where memory is short it would only push out what is in use.
        while free() > 1024 && f.read(&mut piece).is_ok_and(|n| n > 0) {}
    }
}

/// A damaged file makes Windows show a message, and whoever started it waits until somebody closes that. Not here.
fn start() {
    use std::os::windows::process::CommandExt;
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS) };
    let _ = Command::new(crate::smooth()).creation_flags(CREATE_DEFAULT_ERROR_MODE.0).spawn();
}

pub fn watch() {
    if !files().exists() { free_folders(); }
    crate::shop::finish_clouds();
    // Another person may have updated the computer.
    crate::update::settle();
    if !crate::there(crate::RUN, "Smooth") { return; }
    let look = || { sleep(Duration::from_secs(STEP)); bar() };
    // Everything of the sign-in starts together, so half a minute is enough. If Smooth is only late, it hides the taskbar again itself.
    let before = crate::update::before();
    if settled(9, 30, look) { let _ = std::fs::remove_file(before); return; }
    // First of all something to work with. A Smooth that does start after all hides it again.
    give_back();
    if bar().is_none() { start(); }
    if settled(9, 18, look) { return; }
    // The one from before the update still works.
    if before.exists() && std::fs::copy(&before, crate::smooth()).is_ok() { start(); if settled(9, 18, look) { return; } }
    // The choice stays as it was: the next version of Smooth may work again.
    give_back();
    let _ = std::fs::write(crate::folder("LOCALAPPDATA").join(r"Strizh\guard.log"), "Smooth did not start, the Windows taskbar was brought back\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_watcher_is_not_the_bar() {
        assert_eq!(main_of(&[(20, 10), (10, 4)]), Some(10));
        assert_eq!(main_of(&[]), None);
    }
    #[test]
    fn the_newest_engine_is_a_version() {
        let n = |l: &[&str]| newest(l.iter().map(|s| s.to_string()));
        assert_eq!(n(&["99.0.1.2", "143.0.9.1", "143.0.10.0", "SetupMetrics"]).as_deref(), Some("143.0.10.0"));
        assert_eq!(n(&["SetupMetrics"]), None);
    }
    #[test]
    fn the_engine_is_read_only_for_who_uses_it() {
        let home = std::env::temp_dir().join(format!("strizh-used-{}", std::process::id()));
        assert!(!used(&home));
        let web = home.join(r"StrizhMusic\EBWebView"); std::fs::create_dir_all(&web).unwrap();
        let f = std::fs::File::create(web.join("Local State")).unwrap();
        assert!(used(&home));
        f.set_modified(std::time::SystemTime::now() - Duration::from_secs(8 * 24 * 3600)).unwrap();
        assert!(!used(&home), "not for a week");
        let _ = std::fs::remove_dir_all(home);
    }
    #[test]
    fn calm_means_the_same_process() {
        assert!(settled(15, 75, || Some(1)));
        assert!(!settled(15, 75, || None));
        let mut n = 0;
        assert!(!settled(15, 75, || { n += 1; Some(n) }), "starts and dies again and again");
        let mut n = 0;
        assert!(settled(15, 75, || { n += 1; (n > 10).then_some(1) }), "came late");
    }
}
