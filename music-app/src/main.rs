//! "Music": YouTube Music's own free site in a window of its own. Nothing on the page is changed, its advertising included.
#![windows_subsystem = "windows"]
mod cover;
use std::path::PathBuf;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::windows::{IconExtWindows, WindowExtWindows},
    window::{Icon, Theme as Dark, WindowBuilder},
};
use windows::{
    core::{w, HSTRING},
    Win32::{
        Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND},
        System::Threading::{CreateEventW, SetEvent, WaitForSingleObject, INFINITE},
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::{SetForegroundWindow, SW_SHOWNORMAL}},
    },
};
use wry::{NewWindowResponse, Theme, WebContext, WebViewBuilder, WebViewBuilderExtWindows};

const HOME: &str = "https://music.youtube.com/";
const DARK: (u8, u8, u8, u8) = (3, 3, 3, 255);
const ARGS: &str = "--autoplay-policy=no-user-gesture-required --disable-features=msWebOOUI,msPdfOOUI";
/// Without the internet the web view would show an English page of its own.
const OFFLINE: &str = r#"<!doctype html><meta charset=utf-8><style>body{margin:0;height:100vh;display:grid;place-content:center;justify-items:center;gap:14px;background:#030303;color:#eee;font:16px "Segoe UI"}small{color:#999;font-size:13px}button{border:0;border-radius:18px;padding:9px 20px;background:#ff9270;font:600 14px "Segoe UI"}</style><b>Нет подключения к интернету</b><small>Музыка играет только с интернетом</small><button onclick="ipc.postMessage('again')">Попробовать снова</button><script>addEventListener('online',()=>ipc.postMessage('again'))</script>"#;

/// The page has something to show.
const THERE: &str = "if(self===top){const f=()=>ipc.postMessage('there');document.readyState==='loading'?addEventListener('DOMContentLoaded',f):f()}";

enum Do { Wake, Again, There, Net(bool) }

fn host(url: &str) -> &str { url.strip_prefix("https://").and_then(|u| u.split(['/', '?', '#']).next()).unwrap_or("") }
/// The site, and what signing in goes through. The rest belongs in the browser.
fn ours(url: &str) -> bool {
    url.starts_with("data:text/html") || url == "about:blank" || matches!(host(url), "music.youtube.com" | "consent.youtube.com" | "consent.google.com" | "accounts.google.com" | "accounts.google.ru" | "accounts.youtube.com")
}
fn open(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") {
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL) };
    }
}
fn online() -> bool {
    use std::net::ToSocketAddrs;
    ("music.youtube.com", 443).to_socket_addrs().is_ok_and(|mut a| a.next().is_some())
}

/// Without the internet Windows may think over the answer for seconds: not in the window's own thread.
fn ask_net(say: EventLoopProxy<Do>) { std::thread::spawn(move || say.send_event(Do::Net(online()))); }

fn main() -> wry::Result<()> {
    // The second start only shows the first.
    let wake = unsafe { CreateEventW(None, false, false, w!("Local\\Strizh.Music")) }.expect("event");
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS { let _ = unsafe { SetEvent(wake) }; return Ok(()); }
    let events = EventLoopBuilder::<Do>::with_user_event().build();
    let (proxy, page, again, handle) = (events.create_proxy(), events.create_proxy(), events.create_proxy(), wake.0 as isize);
    std::thread::spawn(move || loop {
        unsafe { WaitForSingleObject(HANDLE(handle as *mut _), INFINITE) };
        if proxy.send_event(Do::Wake).is_err() { return; }
    });
    let window = WindowBuilder::new().with_title("Музыка").with_inner_size(LogicalSize::new(1120.0, 740.0)).with_min_inner_size(LogicalSize::new(480.0, 400.0))
        .with_theme(Some(Dark::Dark)).with_background_color(DARK)
        .with_window_icon(std::env::var_os("ProgramFiles").and_then(|p| Icon::from_path(PathBuf::from(p).join(r"Strizh\icons\music.ico"), None).ok())).build(&events).expect("window");
    let mut cover = Some(cover::Cover::new(&window));
    ask_net(events.create_proxy());
    let data = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("StrizhMusic");
    let mut context = WebContext::new(Some(data));
    let view = WebViewBuilder::new_with_web_context(&mut context)
        .with_navigation_handler(|url| { let ok = ours(&url); if !ok { open(&url); } ok })
        .with_new_window_req_handler(|url, _| { if ours(&url) { NewWindowResponse::Allow } else { open(&url); NewWindowResponse::Deny } })
        .with_ipc_handler(move |r| { let _ = match r.body().as_str() { "again" => page.send_event(Do::Again), "there" => page.send_event(Do::There), _ => Ok(()) }; })
        .with_initialization_script(THERE)
        .with_theme(Theme::Dark).with_additional_browser_args(ARGS).with_background_color(DARK)
        // An empty page would lie black over the words.
        .with_visible(false).with_url(HOME).build(&window)?;
    // Whether there is a network, and whether the page has come.
    let (mut net, mut there) = (None, false);
    let me = window.hwnd() as isize;
    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(Do::Wake) => { window.set_minimized(false); let _ = unsafe { SetForegroundWindow(HWND(me as *mut _)) }; }
            Event::UserEvent(Do::Again) => ask_net(again.clone()),
            Event::UserEvent(Do::There) => there = true,
            Event::UserEvent(Do::Net(up)) => match (net.replace(up), up) {
                (None | Some(true), false) => { there = false; let _ = view.load_html(OFFLINE); }
                (Some(false), true) => { let _ = view.load_url(HOME); }
                _ => {}
            },
            Event::WindowEvent { event: WindowEvent::Resized(s), .. } => if let Some(c) = &cover { c.size(s.width, s.height) },
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *flow = ControlFlow::Exit,
            _ => {}
        }
        if there && net.is_some() && cover.take().is_some() { let _ = view.set_visible(true); let _ = view.focus(); }
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_the_site_opens_here() {
        for good in ["https://music.youtube.com/watch?v=a", "https://accounts.google.com/v3/signin", "about:blank"] { assert!(super::ours(good), "{good}"); }
        for bad in ["http://music.youtube.com/", "https://music.youtube.com.evil.org/", "https://evil.org/music.youtube.com", "https://www.youtube.com/", "file:///c:/"] { assert!(!super::ours(bad), "{bad}"); }
    }
}
