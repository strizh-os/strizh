//! The windows of «Настройки» and «Справка», and the screen of the first minutes.
use crate::{face::Face, frame, made::{Look, Ready}, pages::{Guide, Pages, Settings}, set, state, tell, update};
use slint::{winit_030::winit::event::WindowEvent, ComponentHandle};
use std::{cell::RefCell, os::windows::process::CommandExt, rc::Rc, sync::mpsc, time::Duration};
use windows::{core::Owned, Win32::{Foundation::{HANDLE, HWND}, System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED}, UI::{Input::KeyboardAndMouse::{keybd_event, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP}, Shell::{AppVisibility, IAppVisibility}, WindowsAndMessaging::SetForegroundWindow}}};

thread_local! { static FACE: RefCell<Option<Rc<Face>>> = const { RefCell::new(None) }; }
fn there(what: impl FnOnce(&Face) + Send + 'static) { let _ = slint::invoke_from_event_loop(move || { let f = FACE.with_borrow(|f| f.clone()); if let Some(f) = f { what(&f) } }); }

/// Windows opens Start by itself at the first sign-in, right over this window, sometimes a little later.
fn over_start(owner: isize) {
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(shell) = CoCreateInstance::<_, IAppVisibility>(&AppVisibility, None, CLSCTX_ALL) else { return };
        for _ in 0..30 {
            std::thread::sleep(Duration::from_millis(500));
            if !shell.IsLauncherVisible().is_ok_and(|b| b.as_bool()) { continue; }
            for up in [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP] { keybd_event(0x1B, 0, up, 0); }
            std::thread::sleep(Duration::from_millis(400));
            let _ = SetForegroundWindow(HWND(owner as *mut _));
            // Only once: the next time it is the person who opens it.
            return;
        }
    });
}

pub fn run(guide: bool, first: bool, page: &str, one: Option<Owned<HANDLE>>) -> Result<(), slint::PlatformError> {
    frame::start()?;
    // One after another: two of them may want the same file.
    let (jobs, todo) = mpsc::channel::<Option<(String, bool)>>();
    std::thread::spawn(move || for job in todo {
        if let Some((key, on)) = &job { set(key, *on); }
        let s = state(job.as_ref().map(|j| j.0.as_str())); there(move |f| f.tell(&s));
    });
    let pages: Box<dyn Pages> = if guide { Box::new(Guide::new(include_str!("../ui/guide.md"))) } else { Box::new(Settings::new(first, page, serde_json::from_str(include_str!("../ui/catalog.json")).unwrap_or_default())) };
    let (one, work) = (RefCell::new(one), jobs.clone());
    let system = |what: String| { std::thread::spawn(move || {
        let end = match what.as_str() { "update" | "repair" | "back" => Some(update::act(&what)), _ => None };
        let mut v = update::look();
        if let Some(end) = end { v["end"] = serde_json::json!({ "what": what, "error": end.err() }); }
        there(move |f| f.system(&v.to_string()));
    }); };
    let f = Face::new(pages, guide, move |m| match m.split_once(':').unwrap_or((&m, "")) {
        ("settings", p) => frame::settings(p),
        ("shop", ids) => if ids.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b',')) { frame::ours(Some(format!("--catalog={ids}"))); },
        ("system", what) => system(what.into()),
        // What is open now is still the program of the old version.
        ("again", _) => { drop(one.take()); frame::ours(Some("--part=fresh".into())); let _ = slint::quit_event_loop(); }
        ("set", v) => if let Some((key, on)) = v.split_once(':') { let _ = work.send(Some((key.into(), on == "1"))); },
        ("open", v) => frame::open(v),
        ("close", _) => { let _ = slint::quit_event_loop(); }
        _ => {}
    })?;
    f.window.global::<Look>().set_moves(crate::animated());
    FACE.set(Some(f.clone()));
    crate::mark("engine");
    let (size, id, ico) = if guide { ((900, 660), tell::GUIDE, "guide.ico") } else { ((820, 600), tell::TUNE, "tune.ico") };
    let look = jobs.clone();
    frame::show(&f.window, size, id, ico, move |h| {
        if guide { return; }
        let _ = look.send(None); if !first { system("look".into()); }
        if first { over_start(h.0 as isize); }
    // Something may have been changed in Windows' own settings meanwhile.
    }, move |e| { if let (WindowEvent::Focused(true), false) = (e, guide) { let _ = jobs.send(None); } false })?;
    let end = slint::run_event_loop();
    FACE.set(None); end
}

/// What a step of user.ps1 is for the person, and the part of the way it goes to. The two with programs take nearly all the time.
fn step(name: &str) -> (&'static str, f32) {
    match name.trim() {
        "look" | "lock screen" | "animations" => ("Меняю оформление", 0.15),
        "snips" => ("Ставлю снимки экрана", 0.2),
        "files" => ("Ставлю «Файлы»", 0.6),
        "bar" => ("Ставлю панель", 0.95),
        "questions" => ("Готово", 1.0),
        _ => ("Начинаю", 0.05),
    }
}
/// Always a little further and never past the end of the step: how long it takes nobody knows, but it has to be seen that it goes on.
fn further(part: f32, to: f32) -> f32 { if part >= to { part } else { part + (to - part) * 0.02 } }

/// The first sign-in: programs and the look are put in place for a minute or two. Without this there would be a console and a desktop that changes by itself.
pub fn prepare() {
    let script = crate::home().join("user.ps1");
    let work = std::thread::spawn(move || { let _ = std::process::Command::new(crate::powershell()).args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(&script).creation_flags(crate::NO_WINDOW).status(); });
    let shown = frame::start().and_then(|_| Ready::new()).and_then(|w| { frame::bare(w.window()); w.window().set_fullscreen(true); w.show()?; Ok(w) });
    // Whatever happens, the computer is given to the person after six minutes. The script goes on behind.
    let wait = move || for _ in 0..720 { if work.is_finished() { return; } std::thread::sleep(Duration::from_millis(500)); };
    // No window is no reason to do nothing.
    let Ok(window) = shown else { return wait() };
    let ready = window.as_weak();
    std::thread::spawn(move || {
        let (file, mut part, mut now) = (crate::folder("LOCALAPPDATA").join(r"Strizh\step"), 0.0, step(""));
        loop {
            // The file goes away with the last step: the words of that one stay.
            if let Ok(name) = std::fs::read_to_string(&file) { if !name.trim().is_empty() { now = step(&name); } }
            let (what, to) = now;
            part = further(part, to);
            if ready.upgrade_in_event_loop(move |w| { w.set_what(what.into()); w.set_part((part * 100.0) as i32); }).is_err() { return; }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    std::thread::spawn(move || { wait(); let _ = slint::invoke_from_event_loop(|| { let _ = slint::quit_event_loop(); }); });
    let _ = slint::run_event_loop_until_quit();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_first_preparing_only_goes_forward() {
        let script = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../setup/user.ps1")).unwrap();
        let steps: Vec<_> = script.lines().filter_map(|l| l.strip_prefix("Step '")?.split('\'').next()).collect();
        assert!(steps.len() > 4);
        let mut last = 0.0;
        for s in steps { let (what, to) = step(s); assert!(what != "Начинаю", "{s} has no words"); assert!(to >= last, "{s}"); last = to; }
        let mut part = 0.0; for _ in 0..1000 { let next = further(part, 0.6); assert!(next >= part && next <= 0.6); part = next; }
    }
}
