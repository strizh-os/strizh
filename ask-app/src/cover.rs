//! What stands in the window until the page is there. On a slow disk that takes seconds, so one can already write here and even send the question.
//! The page itself has told last time what is where (`look` in ui/chat.js), so nothing moves when it takes over.
use crate::{Do, DARK};
use std::{cell::RefCell, time::{SystemTime, UNIX_EPOCH}};
use tao::{event_loop::EventLoopProxy, platform::windows::WindowExtWindows, window::Window};
use windows::{
    core::{w, Result, HSTRING},
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::{Direct2D::{Common::*, *}, DirectWrite::*, Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, Gdi::*},
        UI::{Controls::{EM_SETLIMITTEXT, EM_SETMARGINS}, HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::SetFocus, Shell::{DefSubclassProc, SetWindowSubclass}, WindowsAndMessaging::*},
    },
};

const FIELD: u32 = 0x27_2323;
const TEXT: u32 = 0xF1_ECEC;
type Color = [u8; 4];
const LIGHT: Color = [0xEC, 0xEC, 0xF1, 255];
const SOFT: Color = [0x23, 0x23, 0x27, 255];
const HINT: Color = [0x9A, 0x9A, 0xA6, 255];
const BODY: &str = "Segoe UI Variable Text";

/// A box or a line of words. Places are in points of the page: left, top, width, height.
#[derive(serde::Deserialize, Clone)]
#[serde(default)]
struct Item { at: [f32; 4], part: String, fill: Option<Color>, line: Option<Color>, all: bool, radius: f32, text: String, color: Option<Color>, font: String, size: f32, weight: i32, cut: bool }
impl Default for Item { fn default() -> Self { Item { at: [0.0; 4], part: String::new(), fill: None, line: None, all: false, radius: 0.0, text: String::new(), color: None, font: BODY.into(), size: 15.0, weight: 400, cut: false } } }
#[derive(serde::Deserialize, Clone, Default)]
pub struct Look { wide: f32, high: f32, pub big: bool, field: [f32; 4], items: Vec<Item>, #[serde(default)] until: f64, #[serde(default)] title: String }

impl Look {
    fn read(t: &str) -> Option<Look> { serde_json::from_str::<Look>(t).ok().filter(|l| l.wide > 0.0 && l.high > 0.0 && !l.items.is_empty()) }
    /// The last one, or the one of a new installation.
    pub fn last() -> Look { std::fs::read_to_string(crate::data().join("look.json")).ok().and_then(|t| Look::read(&t)).or_else(|| Look::read(include_str!("../ui/first.json"))).unwrap_or_default() }
    pub fn keep(t: &str) { if Look::read(t).is_some() { let _ = std::fs::write(crate::data().join("look.json"), t); } }
    /// The same for a window of another size: another screen, or a first start.
    fn fit(mut self, wide: f32, high: f32) -> Look {
        let (x, y) = (wide - self.wide, high - self.high);
        if x.abs() < 1.5 && y.abs() < 1.5 { return self; }
        let half = self.wide / 2.0;
        for i in &mut self.items {
            match i.part.as_str() {
                "back" => { i.at[2] += x; i.at[3] += y; }
                "top" if i.at[0] > half => i.at[0] += x,
                "side" if i.text.is_empty() && i.at[3] > high / 2.0 => i.at[3] += y,
                "mid" => { i.at[0] += x / 2.0; i.at[1] += y / 2.0; }
                "low" => { i.at[0] += x / 2.0; i.at[1] += y; }
                _ => {}
            }
        }
        self.field[0] += x / 2.0; self.field[1] += y; (self.wide, self.high) = (wide, high); self
    }
    /// With the last talk: its name stands above, and its words come with the page.
    fn talk(&self) -> bool { SystemTime::now().duration_since(UNIX_EPOCH).is_ok_and(|n| (n.as_millis() as f64) < self.until) }
}

#[derive(Default)]
struct State { look: Look, talk: bool, sent: Option<String>, say: Option<EventLoopProxy<Do>>, edit: isize, brush: isize, tools: Option<(ID2D1Factory, IDWriteFactory)> }
thread_local! { static STATE: RefCell<State> = RefCell::default(); }

pub struct Cover { all: HWND, edit: HWND }

fn font(h: HWND, size: i32) -> HFONT { unsafe { CreateFontW(-(size * GetDpiForWindow(h) as i32 / 96), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI Variable Text")) } }
fn said(edit: HWND) -> String { let mut t = vec![0u16; 2001]; let n = unsafe { GetWindowTextW(edit, &mut t) } as usize; String::from_utf16_lossy(&t[..n]).trim().to_string() }
fn rect([x, y, w, h]: [f32; 4]) -> D2D_RECT_F { D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h } }

/// Smooth edges and letters like in the page: what GDI draws has steps in every corner.
struct Pen { to: ID2D1DCRenderTarget, write: IDWriteFactory }
impl Pen {
    fn new(h: HWND, dc: HDC, r: &RECT) -> Result<Pen> { unsafe {
        let (paint, write) = STATE.with_borrow_mut(|s| -> Result<_> {
            if s.tools.is_none() { s.tools = Some((D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?, DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?)); }
            Ok(s.tools.clone().unwrap())
        })?;
        let dpi = GetDpiForWindow(h) as f32;
        let to = paint.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE }, dpiX: dpi, dpiY: dpi, ..Default::default() })?;
        to.BindDC(dc, r)?; to.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE); to.BeginDraw();
        Ok(Pen { to, write })
    } }
    fn brush(&self, c: Color) -> Result<ID2D1SolidColorBrush> { let [r, g, b, a] = c.map(|n| n as f32 / 255.0); unsafe { self.to.CreateSolidColorBrush(&D2D1_COLOR_F { r, g, b, a }, None) } }
    fn boxed(&self, i: &Item) -> Result<()> { unsafe {
        let [x, y, w, h] = i.at;
        if let Some(c) = i.fill { let r = i.radius.min(w / 2.0).min(h / 2.0); self.to.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rect(i.at), radiusX: r, radiusY: r }, &self.brush(c)?); }
        if let Some(c) = i.line {
            let b = self.brush(c)?;
            // The line lies inside the box, as in the page.
            if i.all { let r = (i.radius.min(h / 2.0) - 0.5).max(0.0); self.to.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rect([x + 0.5, y + 0.5, w - 1.0, h - 1.0]), radiusX: r, radiusY: r }, &b, 1.0, None); }
            else { self.to.FillRectangle(&rect([x + w - 1.0, y, 1.0, h]), &b); }
        }
        Ok(())
    } }
    fn layout(&self, i: &Item, wide: f32, wrap: bool) -> Result<IDWriteTextLayout> { unsafe {
        let f = self.write.CreateTextFormat(&HSTRING::from(&i.font), None, DWRITE_FONT_WEIGHT(i.weight), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, i.size, w!("ru"))?;
        f.SetWordWrapping(if wrap { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
        if i.cut { let dots = self.write.CreateEllipsisTrimmingSign(&f)?; f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &dots)?; }
        self.write.CreateTextLayout(&i.text.encode_utf16().collect::<Vec<_>>(), &f, wide, 4000.0)
    } }
    fn words(&self, i: &Item) -> Result<()> { let l = self.layout(i, i.at[2] + if i.cut { 0.0 } else { 40.0 }, false)?; self.put(&l, i.at[0], i.at[1], i.color.unwrap_or(LIGHT)) }
    fn put(&self, l: &IDWriteTextLayout, x: f32, y: f32, c: Color) -> Result<()> { unsafe { self.to.DrawTextLayout(windows_numerics::Vector2 { X: x, Y: y }, l, &self.brush(c)?, D2D1_DRAW_TEXT_OPTIONS_NONE); } Ok(()) }
    fn end(self) { let _ = unsafe { self.to.EndDraw(None, None) }; }
}

fn draw(pen: &Pen, look: &Look, talk: bool, sent: Option<&str>) -> Result<()> {
    unsafe { pen.to.Clear(Some(&D2D1_COLOR_F { r: DARK.0 as f32 / 255.0, g: DARK.1 as f32 / 255.0, b: DARK.2 as f32 / 255.0, a: 1.0 })); }
    for i in &look.items {
        if i.part == "mid" && (talk || sent.is_some()) { continue; }
        if i.text.is_empty() { pen.boxed(i)?; }
        else if i.part == "name" { let t = if let Some(q) = sent { q } else if talk { &look.title } else { &i.text }; pen.words(&Item { text: t.into(), cut: true, at: [i.at[0], i.at[1], look.wide - 160.0 - i.at[0], i.at[3]], ..i.clone() })?; }
        else { pen.words(i)?; }
    }
    // Asked: the question stands in the talk already.
    if let Some(q) = sent {
        let low = look.items.iter().find(|i| i.part == "low" && i.radius > 20.0).map_or([23.0, 0.0, look.wide - 46.0, 0.0], |i| i.at);
        let t = Item { text: q.into(), ..Default::default() }; let l = pen.layout(&t, low[2] * 0.8 - 32.0, true)?;
        let mut m = DWRITE_TEXT_METRICS::default(); unsafe { l.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, 24.0, 18.0)?; l.GetMetrics(&mut m)?; }
        let (w, h) = (m.widthIncludingTrailingWhitespace.ceil() + 32.0, m.height + 16.0); let (x, y) = (low[0] + low[2] - w, 75.0);
        pen.boxed(&Item { at: [x, y, w, h], fill: Some(SOFT), radius: 18.0, ..Default::default() })?; pen.put(&l, x + 16.0, y + 8.0, LIGHT)?;
        pen.boxed(&Item { at: [low[0], y + h + 28.0, 11.0, 11.0], fill: Some(LIGHT), radius: 5.5, ..Default::default() })?;
    }
    Ok(())
}

unsafe extern "system" fn paint(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        WM_CTLCOLOREDIT => { let dc = HDC(a.0 as *mut _); SetTextColor(dc, COLORREF(TEXT)); SetBkColor(dc, COLORREF(FIELD)); return LRESULT(STATE.with_borrow(|s| s.brush)); }
        WM_SETFOCUS => { STATE.with_borrow(|s| s.edit).ne(&0).then(|| SetFocus(Some(HWND(STATE.with_borrow(|s| s.edit) as *mut _)))); return LRESULT(0); }
        WM_LBUTTONDOWN => { let _ = SetFocus(Some(HWND(STATE.with_borrow(|s| s.edit) as *mut _))); return LRESULT(0); }
        WM_PAINT => {}
        _ => return DefWindowProcW(h, m, a, b),
    }
    let (mut p, mut r) = (PAINTSTRUCT::default(), RECT::default());
    let dc = BeginPaint(h, &mut p); let _ = GetClientRect(h, &mut r);
    if let Ok(pen) = Pen::new(h, dc, &r) { let (look, talk, sent) = STATE.with_borrow(|s| (s.look.clone(), s.talk, s.sent.clone())); let _ = draw(&pen, &look, talk, sent.as_deref()); pen.end(); }
    let _ = EndPaint(h, &p);
    LRESULT(0)
}

unsafe extern "system" fn keys(h: HWND, m: u32, a: WPARAM, b: LPARAM, _: usize, _: usize) -> LRESULT {
    match (m, a.0) {
        (WM_KEYDOWN, 0x0D) => {
            let q = said(h);
            if !q.is_empty() && STATE.with_borrow_mut(|s| if s.sent.is_none() { s.sent = Some(q); true } else { false }) { let _ = SetWindowTextW(h, w!("")); if let Ok(all) = GetParent(h) { let _ = InvalidateRect(Some(all), None, true); } }
            return LRESULT(0);
        }
        (WM_KEYDOWN, 0x1B) => { STATE.with_borrow(|s| if let Some(say) = &s.say { let _ = say.send_event(Do::Chat("hide".into())); }); return LRESULT(0); }
        // Their sound of "not allowed" in a field of one line.
        (WM_CHAR, 0x0D | 0x1B | 0x09) => return LRESULT(0),
        _ => {}
    }
    let end = DefSubclassProc(h, m, a, b);
    // It paints itself over when the focus comes or goes, and not through WM_PAINT.
    if matches!(m, WM_SETFOCUS | WM_KILLFOCUS) { let _ = InvalidateRect(Some(h), None, true); }
    if m == WM_PAINT && GetWindowTextLengthW(h) == 0 {
        let _ = HideCaret(Some(h)); let (dc, mut r) = (GetDC(Some(h)), RECT::default()); let _ = GetClientRect(h, &mut r);
        if let Ok(pen) = Pen::new(h, dc, &r) {
            pen.to.Clear(Some(&D2D1_COLOR_F { r: 0x23 as f32 / 255.0, g: 0x23 as f32 / 255.0, b: 0x27 as f32 / 255.0, a: 1.0 }));
            let _ = pen.words(&Item { at: [0.0, 0.0, 300.0, 20.0], text: "Спросите что угодно".into(), color: Some(HINT), ..Default::default() }); pen.end();
        }
        ReleaseDC(Some(h), dc); let _ = ShowCaret(Some(h));
    }
    // The first letter takes the hint away, the last one brings it back.
    if matches!(m, WM_CHAR | WM_KEYDOWN) && GetWindowTextLengthW(h) <= 1 { let _ = InvalidateRect(Some(h), None, true); }
    end
}

impl Cover {
    pub fn new(window: &Window, look: Look, say: EventLoopProxy<Do>) -> Cover {
        let (s, me) = (window.inner_size(), HWND(window.hwnd() as *mut _)); let (wide, high) = (s.width as i32, s.height as i32);
        unsafe {
            let k = GetDpiForWindow(me) as f32 / 96.0; let look = look.fit(wide as f32 / k, high as f32 / k); let ([x, y, w, _], talk) = (look.field, look.talk());
            let brush = CreateSolidBrush(COLORREF(u32::from_le_bytes([DARK.0, DARK.1, DARK.2, 0])));
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(paint), hbrBackground: brush, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), lpszClassName: w!("AskOpening"), ..Default::default() });
            STATE.set(State { look, talk, say: Some(say), brush: CreateSolidBrush(COLORREF(FIELD)).0 as isize, ..Default::default() });
            let all = CreateWindowExW(Default::default(), w!("AskOpening"), w!(""), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN, 0, 0, wide, high, Some(me), None, None, None).unwrap_or_default();
            let px = |n: f32| (n * k).round() as i32; let f = font(me, 15);
            let edit = CreateWindowExW(Default::default(), w!("EDIT"), w!(""), WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32), px(x), px(y + 2.0), px(w), px(21.0), Some(all), None, None, None).unwrap_or_default();
            SendMessageW(edit, WM_SETFONT, Some(WPARAM(f.0 as usize)), Some(LPARAM(1))); SendMessageW(edit, EM_SETMARGINS, Some(WPARAM(3)), Some(LPARAM(0))); SendMessageW(edit, EM_SETLIMITTEXT, Some(WPARAM(2000)), None); let _ = SetWindowSubclass(edit, Some(keys), 1, 0);
            STATE.with_borrow_mut(|s| s.edit = edit.0 as isize);
            Cover { all, edit }
        }
    }
    pub fn focus(&self) { unsafe { let _ = SetFocus(Some(self.edit)); let _ = UpdateWindow(self.all); } }
    /// The question that was sent, and what is still in the field.
    pub fn end(self) -> (Option<String>, String) {
        let draft = said(self.edit); let s = STATE.take();
        unsafe { let _ = DestroyWindow(self.all); let _ = DeleteObject(HGDIOBJ(s.brush as *mut _)); }
        (s.sent, draft)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_first_look_is_whole_and_fits_other_sizes() {
        let l = Look::read(include_str!("../ui/first.json")).expect("a look");
        for part in ["back", "top", "name", "mid", "low"] { assert!(l.items.iter().any(|i| i.part == part), "{part}"); }
        assert!(!l.big && !l.talk() && l.field[2] > 300.0);
        let (y, name) = (l.field[1], l.items.iter().find(|i| i.part == "name").unwrap().at); let n = l.fit(600.0, 600.0);
        assert!(n.field[1] < y && n.items.iter().find(|i| i.part == "name").unwrap().at == name);
        assert!(n.items.iter().filter(|i| i.part == "back").all(|i| i.at[2] <= 601.0 && i.at[3] <= 601.0));
    }
    #[test]
    fn nonsense_is_no_look() { for t in ["", "{}", "[]", r#"{"wide":0,"high":0,"big":true,"field":[0,0,0,0],"items":[]}"#] { assert!(Look::read(t).is_none(), "{t}"); } }
}
