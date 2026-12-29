//! What Windows wants of every window of ours: its place, its picture, its name on the bar.
use slint::{winit_030::{winit::event::WindowEvent, EventResult, WinitWindowAccessor}, ComponentHandle, PhysicalPosition};
use std::{cell::Cell, time::Duration};
use windows::{core::{HSTRING, PCWSTR}, Win32::{Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM}, UI::{HiDpi::GetDpiForSystem, Shell::{DefSubclassProc, SetWindowSubclass, ShellExecuteW}, WindowsAndMessaging::{GetSystemMetrics, LoadImageW, SendMessageW, SystemParametersInfoW, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_LOADFROMFILE, SM_CXICON, SM_CXSMICON, SPI_GETWORKAREA, SW_SHOWNORMAL, WM_NCACTIVATE, WM_NCPAINT, WM_SETICON}}}};

/// Drawn by the processor, without a browser and without a graphics card.
pub fn start() -> Result<(), slint::PlatformError> { slint::BackendSelector::new().backend_name("winit".into()).renderer_name("software".into()).select() }
/// The middle of the screen, over the bar, before anybody sees the window.
fn middle(w: &slint::Window, (wide, high): (i32, i32)) {
    let (mut r, dpi) = (RECT::default(), unsafe { GetDpiForSystem() } as i32);
    if unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as _), Default::default()) }.is_err() { return; }
    let (wide, high) = ((wide * dpi / 96 + 16).min(r.right - r.left), (high * dpi / 96 + 40).min(r.bottom - r.top));
    w.set_position(PhysicalPosition::new(r.left + (r.right - r.left - wide) / 2, r.top + (r.bottom - r.top - high) / 2));
}
fn icon(h: HWND, name: &str) {
    let Some(file) = std::env::current_exe().ok().map(|e| HSTRING::from(e.with_file_name(name).as_path())) else { return };
    for (which, size) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] { unsafe { let n = GetSystemMetrics(size); if let Ok(i) = LoadImageW(None, &file, IMAGE_ICON, n, n, LR_LOADFROMFILE) { SendMessageW(h, WM_SETICON, Some(WPARAM(which as usize)), Some(LPARAM(i.0 as isize))); } } }
}

/// Shows the window in the middle and dresses it, `then` is done when its first picture is there. `event` sees what happens to it later; true is "that was mine".
pub fn show<W: ComponentHandle + 'static>(w: &W, size: (i32, i32), id: PCWSTR, ico: &'static str, then: impl FnOnce(HWND) + 'static, event: impl Fn(&WindowEvent) -> bool + 'static) -> Result<(), slint::PlatformError> {
    middle(w.window(), size);
    let (dressed, then) = (Cell::new(false), Cell::new(Some(then)));
    w.window().on_winit_window_event(move |w, e| {
        // The number of a window of winit is its handle. It is there from the first event on, a moment before anybody sees it.
        let Some(h) = w.with_winit_window(|w| HWND(u64::from(w.id()) as usize as *mut _)) else { return EventResult::Propagate };
        if !dressed.replace(true) { crate::tell::name_window(h.0 as isize, id); icon(h, ico); }
        // What loads the disk waits until the picture is there.
        if let WindowEvent::RedrawRequested = e { if let Some(then) = then.take() { crate::mark("window"); slint::Timer::single_shot(Duration::ZERO, move || { crate::mark("page"); then(h) }); } }
        if event(e) { EventResult::PreventDefault } else { EventResult::Propagate }
    });
    w.show()
}
/// A window without a title still has one for Windows, which paints it for a moment when another window comes to the front.
pub fn bare(w: &slint::Window) {
    let done = Cell::new(false);
    w.on_winit_window_event(move |w, _| {
        if !done.get() { if let Some(h) = w.with_winit_window(|w| HWND(u64::from(w.id()) as usize as *mut _)) { done.set(unsafe { SetWindowSubclass(h, Some(no_title), 1, 0) }.as_bool()); } }
        EventResult::Propagate
    });
}
unsafe extern "system" fn no_title(h: HWND, m: u32, a: WPARAM, b: LPARAM, _: usize, _: usize) -> LRESULT {
    match m {
        // -1: everything as usual, only nothing is painted.
        WM_NCACTIVATE => DefSubclassProc(h, m, a, LPARAM(-1)),
        WM_NCPAINT => LRESULT(0),
        _ => DefSubclassProc(h, m, a, b),
    }
}
/// Only the places the program knows.
pub fn open(name: &str) { if let Some(p) = crate::place(name) { unsafe { ShellExecuteW(None, windows::core::w!("open"), &HSTRING::from(p), None, None, SW_SHOWNORMAL) }; } }
/// Another window of ours.
pub fn ours(arg: Option<String>) { if let Ok(e) = std::env::current_exe() { let _ = std::process::Command::new(e).args(arg).spawn(); } }
pub fn settings(page: &str) { ours(crate::part(page).map(|_| format!("--part={page}"))) }
