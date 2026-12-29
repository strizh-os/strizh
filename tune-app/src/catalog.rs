//! The window of «Каталог». It draws itself, without a browser engine: on a hard disk that one alone took five seconds to start.
use crate::{frame, front::Front, made::{pixels, Look}, mark, shop, tell};
use slint::{winit_030::winit::event::{ElementState, MouseButton, WindowEvent}, ComponentHandle};
use std::{cell::RefCell, rc::Rc, sync::{mpsc, Arc, Mutex}, time::Duration};
use windows::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, ASFW_ANY};

thread_local! { static FRONT: RefCell<Option<Rc<Front>>> = const { RefCell::new(None) }; }
/// Whatever thread it comes from, it is done where the window lives.
fn there(what: impl FnOnce(&Front) + Send + 'static) { let _ = slint::invoke_from_event_loop(move || { let f = FRONT.with_borrow(|f| f.clone()); if let Some(f) = f { what(&f) } }); }

pub fn run(picks: Vec<String>) -> Result<(), slint::PlatformError> {
    frame::start()?;
    // What the page starts with, so that it does not come up empty. Asked on a thread of its own: the window needs another kind of COM.
    let counter = shop::Counter::open(|s| there(move |f| f.tell(&s)));
    let c = counter.clone(); let now = std::thread::spawn(move || c.now()).join().unwrap_or_default();

    // A picture may have to come from the internet first, so there are a few who fetch them.
    let (want, todo) = mpsc::channel::<String>(); let todo = Arc::new(Mutex::new(todo));
    for _ in 0..3 { let todo = todo.clone(); std::thread::spawn(move || loop { let Ok(name) = todo.lock().unwrap().recv() else { return }; let p = shop::picture(&name).and_then(|b| pixels(&b)); there(move |f| f.picture(&name, p)); }); }

    let ask = counter.clone();
    let f = Front::new(picks, move |m| match m.split_once(':').unwrap_or((&m, "")) {
        ("settings", p) => frame::settings(p),
        ("open", v) => frame::open(v),
        // What opens now comes to the front: the browser with the sign-in would stay behind this window.
        _ => { let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) }; let c = ask.clone(); std::thread::spawn(move || c.ask(&m)); }
    }, move |name| { let _ = want.send(name); })?;
    f.window.global::<Look>().set_moves(crate::animated());
    FRONT.set(Some(f.clone()));
    f.tell(&now);
    mark("engine");
    let on = f.clone();
    frame::show(&f.window, (900, 660), tell::CATALOG, "catalog.ico", move |_| { std::thread::spawn(move || loop { counter.ask("look"); std::thread::sleep(Duration::from_secs(5)); }); },
        // The side button of the mouse goes back, as in every browser.
        move |e| { let back = matches!(e, WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Back, .. }); if back { on.back(); } back })?;
    let end = slint::run_event_loop();
    FRONT.set(None); end
}
