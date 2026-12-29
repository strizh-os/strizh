//! What stands in the window until the site is there: on a slow disk that takes seconds, and an empty window looks broken.
use crate::DARK;
use tao::{platform::windows::WindowExtWindows, window::Window};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::*,
        UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    },
};

pub struct Cover(HWND);

unsafe fn line(dc: HDC, r: &RECT, k: i32, (top, size, weight, color): (i32, i32, i32, u32), name: PCWSTR, t: &str) {
    let middle = (r.bottom - r.top) / 2;
    let mut at = RECT { left: 0, right: r.right, top: middle + top * k / 96, bottom: middle + (top + size * 2) * k / 96 };
    let f = CreateFontW(-(size * k / 96), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, name);
    let old = SelectObject(dc, f.into()); SetTextColor(dc, COLORREF(color));
    DrawTextW(dc, &mut t.encode_utf16().collect::<Vec<_>>(), &mut at, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
    SelectObject(dc, old); let _ = DeleteObject(f.into());
}

unsafe extern "system" fn paint(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    if m != WM_PAINT { return DefWindowProcW(h, m, a, b); }
    let (mut p, mut r) = (PAINTSTRUCT::default(), RECT::default());
    let dc = BeginPaint(h, &mut p); let _ = GetClientRect(h, &mut r); SetBkMode(dc, TRANSPARENT);
    let k = GetDpiForWindow(h) as i32;
    line(dc, &r, k, (-50, 28, 600, 0xEE_EEEE), w!("Segoe UI Variable Display"), "Музыка");
    line(dc, &r, k, (6, 14, 400, 0x99_9999), w!("Segoe UI Variable Text"), "Открываю YouTube Music…");
    let _ = EndPaint(h, &p);
    LRESULT(0)
}

impl Cover {
    pub fn new(window: &Window) -> Cover {
        let s = window.inner_size();
        unsafe {
            RegisterClassW(&WNDCLASSW { style: CS_HREDRAW | CS_VREDRAW, lpfnWndProc: Some(paint), hbrBackground: CreateSolidBrush(COLORREF(u32::from_le_bytes([DARK.0, DARK.1, DARK.2, 0]))), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), lpszClassName: w!("MusicOpening"), ..Default::default() });
            let h = CreateWindowExW(Default::default(), w!("MusicOpening"), w!(""), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS, 0, 0, s.width as i32, s.height as i32, Some(HWND(window.hwnd() as *mut _)), None, None, None).unwrap_or_default();
            let _ = UpdateWindow(h);
            Cover(h)
        }
    }
    pub fn size(&self, width: u32, height: u32) { let _ = unsafe { SetWindowPos(self.0, None, 0, 0, width as i32, height as i32, SWP_NOZORDER | SWP_NOACTIVATE) }; }
}
impl Drop for Cover { fn drop(&mut self) { let _ = unsafe { DestroyWindow(self.0) }; } }
