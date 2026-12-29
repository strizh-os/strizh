//! "Ask": a small window above the bar. Starts on a click, leaves the memory soon after it is hidden.
#![windows_subsystem = "windows"]
mod cover;
use std::{borrow::Cow, path::PathBuf, time::{Duration, Instant}};
use tao::{
    dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize},
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::windows::{WindowBuilderExtWindows, WindowExtWindows},
    window::{Window, WindowBuilder},
};
use windows::{
    core::{w, HSTRING},
    Win32::{
        Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND, RECT},
        Graphics::{Dwm::{DwmFlush, DwmSetWindowAttribute, DWMWA_CLOAK, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND}, Gdi::{RedrawWindow, RDW_ALLCHILDREN, RDW_INVALIDATE, RDW_UPDATENOW}},
        System::Threading::{CreateEventW, SetEvent, WaitForSingleObject, INFINITE},
        UI::{
            Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY},
            Shell::ShellExecuteW,
            WindowsAndMessaging::{GetForegroundWindow, GetWindowLongPtrW, SetForegroundWindow, SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, SystemParametersInfoW, GWL_EXSTYLE, LWA_ALPHA, SPI_GETCLIENTAREAANIMATION, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_LAYERED, SW_SHOWNORMAL, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS},
        },
    },
};
use wry::{http::Response, NewWindowResponse, Rect, Theme, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};
use webview2_com::CallDevToolsProtocolMethodCompletedHandler;

const SMALL: LogicalSize<f64> = LogicalSize::new(640.0, 680.0);
const BIG: LogicalSize<f64> = LogicalSize::new(1100.0, 820.0);
/// The chat's top line, which stays in sight while Google's page is shown.
const HEADER: f64 = 52.0;
/// A hidden window stays this long for a quick second question, then the program ends.
const KEEP: Duration = Duration::from_secs(90);
/// How often a visible window looks whether the person went elsewhere. The focus events of the window do not tell:
/// it loses the focus to its own web view as well.
const LOOK: Duration = Duration::from_millis(150);
/// The click that opened the window may still be giving the focus to the bar.
const GRACE: Duration = Duration::from_millis(900);
const ARGS: &str = "--autoplay-policy=no-user-gesture-required --disable-features=msWebOOUI,msPdfOOUI --disable-background-networking";
const DARK: (u8, u8, u8, u8) = (20, 20, 22, 255);

/// `Chat` is our own page and may command the program. `Engine` is Google's: its words only go on to the chat.
enum Do { Toggle, Chat(String), Engine(String), Shot(String, String) }

fn data() -> PathBuf { PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Ask") }

/// Windows' own dictation, Win+H, types into the focused field.
fn dictate() {
    let key = |k: u16, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(k), dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } };
    unsafe { SendInput(&[key(0x5B, false), key(0x48, false), key(0x48, true), key(0x5B, true)], std::mem::size_of::<INPUT>() as i32) };
}

fn open(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") {
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL) };
    }
}

/// By name: anyone can make a page of their own at sites.google.com.
fn google(url: &str) -> bool {
    let host = url.strip_prefix("https://").and_then(|u| u.split(['/', '?', '#']).next()).unwrap_or("");
    url == "about:blank" || matches!(host, "google.com" | "www.google.com" | "consent.google.com" | "accounts.google.com" | "ogs.google.com" | "www.google.ru" | "consent.google.ru")
}

#[derive(serde::Deserialize)]
struct Part { id: String, x: f64, y: f64, w: f64, h: f64 }

/// A picture of a part of Google's page, also of what is scrolled away.
fn shot(engine: &WebView, part: Part, done: EventLoopProxy<Do>) -> windows::core::Result<()> {
    let ask = serde_json::json!({ "format": "jpeg", "quality": 85, "captureBeyondViewport": true,
        "clip": { "x": part.x, "y": part.y, "width": part.w.clamp(1.0, 1200.0), "height": part.h.clamp(1.0, 1200.0), "scale": 1 } }).to_string();
    let end = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |_, answer| {
        let data = serde_json::from_str::<serde_json::Value>(&answer).ok().and_then(|v| v["data"].as_str().map(str::to_owned));
        if let Some(data) = data { let _ = done.send_event(Do::Shot(part.id, data)); }
        Ok(())
    }));
    unsafe { engine.controller().CoreWebView2()?.CallDevToolsProtocolMethod(w!("Page.captureScreenshot"), &HSTRING::from(ask), &end) }
}

fn file(path: &str) -> Response<Cow<'static, [u8]>> {
    let (kind, body): (_, &'static [u8]) = match path {
        "/chat.js" => ("text/javascript", include_bytes!("../ui/chat.js")),
        "/" => ("text/html", include_bytes!("../ui/index.html")),
        _ => return Response::builder().status(404).body(Cow::Borrowed(&[][..])).unwrap(),
    };
    Response::builder().header("Content-Type", format!("{kind}; charset=utf-8")).body(Cow::Borrowed(body)).unwrap()
}

fn place(window: &Window, size: LogicalSize<f64>) {
    let mut r = RECT::default();
    let _ = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    let k = window.scale_factor();
    let gap = (12.0 * k) as i32;
    let (w, h) = (((size.width * k) as i32).min(r.right - r.left - 2 * gap), ((size.height * k) as i32).min(r.bottom - r.top - 2 * gap));
    window.set_inner_size(PhysicalSize::new(w as u32, h as u32));
    window.set_outer_position(PhysicalPosition::new(r.left + (r.right - r.left - w) / 2, r.bottom - gap - h));
}

/// Windows' own switch: Settings, Accessibility, Visual effects. Our setup turns it off on very weak computers.
fn animated() -> bool {
    let mut on = 1i32;
    let _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    on != 0
}

/// Shows the window rising from the bar, or lets it sink back.
fn slide(window: &Window, show: bool) {
    let h = HWND(window.hwnd() as *mut _);
    let alpha = |a: f64| unsafe { let _ = SetLayeredWindowAttributes(h, Default::default(), (a * 255.0) as u8, LWA_ALPHA); };
    let layered = || unsafe { SetWindowLongPtrW(h, GWL_EXSTYLE, GetWindowLongPtrW(h, GWL_EXSTYLE) | WS_EX_LAYERED.0 as isize) };
    let cloak = |on: i32| unsafe { let _ = DwmSetWindowAttribute(h, DWMWA_CLOAK, &on as *const _ as _, 4); };
    let (moves, end) = (animated(), window.outer_position().unwrap_or_default());
    // Showing the window resets its style, so it becomes transparent only after that, and nobody sees it before.
    if show { cloak(1); window.set_visible(true); }
    layered();
    alpha(if show && moves { 0.0 } else { 1.0 });
    // Painted before anybody sees it, or it would rise empty.
    if show { unsafe { let _ = RedrawWindow(Some(h), None, None, RDW_INVALIDATE | RDW_UPDATENOW | RDW_ALLCHILDREN); } cloak(0); window.set_focus(); }
    if moves {
        let (time, way) = if show { (0.20, 36.0) } else { (0.12, 18.0) };
        let start = Instant::now();
        loop {
            let t = (start.elapsed().as_secs_f64() / time).min(1.0);
            // How far from its place: fast at first when it comes, fast at the end when it goes.
            let away = if show { (1.0 - t).powi(3) } else { t * t };
            let y = end.y + (away * way * window.scale_factor()).round() as i32;
            unsafe { let _ = SetWindowPos(h, None, end.x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); }
            alpha(if show { (t * 1.6).min(1.0) } else { 1.0 - t });
            if t >= 1.0 { break; }
            // Waits for the next frame of the screen.
            if unsafe { DwmFlush() }.is_err() { std::thread::sleep(Duration::from_millis(8)); }
        }
    }
    if !show { window.set_visible(false); window.set_outer_position(end); }
}

/// Google's page works beside the visible part of the window, not hidden: a hidden page is put to sleep.
fn layout(window: &Window, chat: &WebView, engine: Option<&WebView>, page: bool) {
    let s: LogicalSize<f64> = window.inner_size().to_logical(window.scale_factor());
    let rect = |x: f64, y: f64, w: f64, h: f64| Rect { position: LogicalPosition::new(x, y).into(), size: LogicalSize::new(w, h).into() };
    let _ = chat.set_bounds(rect(0.0, 0.0, s.width, if page { HEADER } else { s.height }));
    if let Some(e) = engine { let _ = e.set_bounds(rect(if page { 0.0 } else { s.width + 50.0 }, HEADER, s.width, s.height - HEADER)); }
}

fn main() -> wry::Result<()> {
    // The second start only wakes the first.
    let wake = unsafe { CreateEventW(None, false, false, w!("Local\\Ask.Toggle")) }.expect("event");
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS { let _ = unsafe { SetEvent(wake) }; return Ok(()); }

    let events = EventLoopBuilder::<Do>::with_user_event().build();
    let (proxy, from_chat, from_engine, handle) = (events.create_proxy(), events.create_proxy(), events.create_proxy(), wake.0 as isize);
    std::thread::spawn(move || loop {
        unsafe { WaitForSingleObject(windows::Win32::Foundation::HANDLE(handle as *mut _), INFINITE) };
        if proxy.send_event(Do::Toggle).is_err() { return; }
    });

    let window = WindowBuilder::new().with_title("Спросить").with_inner_size(SMALL).with_decorations(false).with_resizable(false)
        .with_always_on_top(true).with_visible(false).with_skip_taskbar(true).with_background_color(DARK).build(&events).expect("window");
    unsafe { let _ = DwmSetWindowAttribute(HWND(window.hwnd() as *mut _), DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND as *const _ as _, 4); }

    // The window comes in the size it had, not in one that changes when the page is there.
    let look = cover::Look::last(); let size = if look.big { BIG } else { SMALL };
    place(&window, size);
    let cover = cover::Cover::new(&window, look, events.create_proxy());
    slide(&window, true);
    cover.focus();

    let mut context = WebContext::new(Some(data().join("web")));
    let chat = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("ask".into(), |_, r| file(r.uri().path()))
        .with_ipc_handler(move |r| { let _ = from_chat.send_event(Do::Chat(r.body().clone())); })
        .with_navigation_handler(|url| url.starts_with("http://ask.localhost/") || url.starts_with("ask://localhost/"))
        .with_additional_browser_args(ARGS).with_background_color(DARK).with_url("ask://localhost/")
        // An empty page would lie black over the words; it comes out when it has something to show.
        .with_visible(false).with_focused(false).build_as_child(&window)?;

    let mut engine: Option<WebView> = None;
    let mut waiting: Option<String> = None;
    // Whether the page of the engine has already said something: before that it hears nothing.
    let mut up = false;
    let mut cover = Some(cover);
    let (mut size, mut page, mut pinned) = (size, false, false);
    let mut hidden: Option<Instant> = None;
    let mut shown = Instant::now();
    let mut ready = false;
    let me = window.hwnd() as isize;
    events.run(move |event, _, flow| {
        let mut hide = false;
        match event {
            Event::NewEvents(StartCause::Init) => { shown = Instant::now(); layout(&window, &chat, None, page); }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) if hidden.is_some() => { *flow = ControlFlow::Exit; return; }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                if unsafe { GetForegroundWindow() }.0 as isize != me {
                    if shown.elapsed() <= GRACE { let _ = unsafe { SetForegroundWindow(HWND(me as *mut _)) }; } else if !pinned { hide = true }
                }
            }
            // A click on the icon first takes the focus away and so hides the window; it must not come right back.
            Event::UserEvent(Do::Toggle) => match hidden {
                // Impatient clicks while it is still opening.
                None if !ready => {}
                None => hide = true,
                Some(t) if t.elapsed() < Duration::from_millis(900) => {}
                Some(_) => { hidden = None; shown = Instant::now(); place(&window, size); let _ = chat.evaluate_script("__shown()"); slide(&window, true); let _ = chat.focus(); }
            },
            Event::UserEvent(Do::Engine(m)) => {
                up = true;
                if let (Some(first), Some(e)) = (waiting.take(), &engine) { let _ = e.evaluate_script(&format!("__engine({first})")); }
                let _ = chat.evaluate_script(&format!("__ui({})", serde_json::to_string(&m).unwrap_or_default()));
            }
            Event::UserEvent(Do::Shot(id, data)) => { let _ = chat.evaluate_script(&format!("__shot({},{})", serde_json::json!(id), serde_json::json!(data))); }
            Event::UserEvent(Do::Chat(m)) => match m.split_once(':').unwrap_or((&m, "")) {
                // The page draws nothing while it is hidden, and empty it would lie over the field. So it first draws itself beside the window.
                ("ready", _) if !ready => {
                    ready = true;
                    let _ = chat.set_bounds(Rect { position: LogicalPosition::new(5000.0, 0.0).into(), size: window.inner_size().into() });
                    let _ = chat.set_visible(true);
                    let _ = chat.evaluate_script("{const f=()=>ipc.postMessage('drawn');requestAnimationFrame(()=>requestAnimationFrame(()=>setTimeout(f,400)));setTimeout(f,1500)}");
                }
                ("drawn", _) => if let Some(c) = cover.take() {
                    layout(&window, &chat, engine.as_ref(), page);
                    let (sent, draft) = c.end();
                    let _ = chat.evaluate_script(&format!("__begin({},{})", serde_json::json!(sent), serde_json::json!(draft)));
                    let _ = chat.focus();
                }
                ("hide", _) => hide = true,
                ("mic", _) => dictate(),
                ("drag", _) => { let _ = window.drag_window(); }
                ("pin", v) => pinned = v == "1",
                ("look", _) => cover::Look::keep(&m["look:".len()..]),
                ("big", v) => if (v == "1") != (size == BIG) { size = if v == "1" { BIG } else { SMALL }; place(&window, size); layout(&window, &chat, engine.as_ref(), page); }
                ("page", v) => { page = v == "1"; layout(&window, &chat, engine.as_ref(), page); let _ = if let (true, Some(e)) = (page, &engine) { e.focus() } else { chat.focus() }; }
                ("open", url) => open(url),
                ("network", _) => { unsafe { ShellExecuteW(None, w!("open"), w!("ms-settings:network-status"), None, None, SW_SHOWNORMAL) }; }
                // The page could not be loaded: the next question starts with a new one.
                ("reset", _) => { engine = None; waiting = None; up = false; }
                ("shot", part) => if let (Some(e), Ok(part)) = (&engine, serde_json::from_str(part)) { let _ = shot(e, part, from_engine.clone()); },
                ("engine", json) if up && waiting.is_none() => if let Some(e) = &engine { let _ = e.evaluate_script(&format!("__engine({json})")); },
                // Google's page costs memory, so it starts when the person begins to write, and is there by the time the question is.
                (what @ ("engine" | "warm"), json) => {
                    if what == "engine" { waiting = Some(json.into()); }
                    if engine.is_none() {
                        let say = from_engine.clone();
                        engine = WebViewBuilder::new_with_web_context(&mut context)
                            .with_initialization_script(concat!(include_str!("../ui/answer.js"), "\n", include_str!("../ui/engine.js")))
                            .with_ipc_handler(move |r| { let _ = say.send_event(Do::Engine(r.body().clone())); })
                            .with_navigation_handler(|url| google(&url))
                            .with_new_window_req_handler(|url, _| { open(&url); NewWindowResponse::Deny })
                            .with_bounds(Rect { position: LogicalPosition::new(5000.0, HEADER).into(), size: LogicalSize::new(size.width, size.height - HEADER).into() })
                            .with_theme(Theme::Dark).with_focused(false).with_additional_browser_args(ARGS).with_background_color(DARK).with_url("about:blank")
                            .build_as_child(&window).ok();
                        layout(&window, &chat, engine.as_ref(), page);
                        if engine.is_none() && waiting.take().is_some() { let _ = chat.evaluate_script("__ui('{\"failed\":true}')"); }
                    }
                }
                _ => {}
            },
            Event::WindowEvent { event: WindowEvent::Focused(true), .. } if cover.is_some() => if let Some(c) = &cover { c.focus() },
            Event::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }, .. } => layout(&window, &chat, engine.as_ref(), page),
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => { *flow = ControlFlow::Exit; return; }
            _ => {}
        }
        if hide && hidden.is_none() { slide(&window, false); hidden = Some(Instant::now()); let _ = chat.evaluate_script("__hidden()"); }
        *flow = match hidden { Some(t) => ControlFlow::WaitUntil(t + KEEP), None => ControlFlow::WaitUntil(Instant::now() + LOOK) };
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_google_opens_in_the_engine() {
        for good in ["about:blank", "https://www.google.com/search?q=a", "https://consent.google.com/m", "https://google.com/sorry"] { assert!(super::google(good), "{good}"); }
        for bad in ["http://www.google.com/", "https://google.com.evil.org/", "https://evil.org/?.google.com", "file:///c:/", "https://notgoogle.com/", "https://sites.google.com/view/x"] { assert!(!super::google(bad), "{bad}"); }
    }
}
