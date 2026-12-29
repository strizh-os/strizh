//! The windows made from `window/*.slint`, and what all of them need to be filled.
use slint::{Model, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel};
slint::include_modules!();

pub fn sync<T: Clone + PartialEq + 'static>(m: &VecModel<T>, new: Vec<T>) {
    while m.row_count() > new.len() { m.remove(m.row_count() - 1); }
    for (i, x) in new.into_iter().enumerate() { if i >= m.row_count() { m.push(x); } else if m.row_data(i).as_ref() != Some(&x) { m.set_row_data(i, x); } }
}
pub fn letter(name: &str) -> SharedString { name.chars().next().map(String::from).unwrap_or_default().into() }
pub fn glyph(code: &str) -> SharedString { u32::from_str_radix(code, 16).ok().and_then(char::from_u32).map(String::from).unwrap_or_default().into() }
pub type Pixels = SharedPixelBuffer<Rgba8Pixel>;
pub fn pixels(webp: &[u8]) -> Option<Pixels> { let i = image::load_from_memory_with_format(webp, image::ImageFormat::WebP).ok()?.to_rgba8(); Some(SharedPixelBuffer::clone_from_slice(i.as_raw(), i.width(), i.height())) }
