#!/usr/bin/env python3
"""ViewRS v0.2.35 (MIT, github.com/pandaJS404/ViewRS) in Russian: its texts are Chinese and lie right in the code. And with HEIC.
Usage: patch.py <folder with the source>. Then build.cmd there, on Windows."""
import json, re, sys
from pathlib import Path

HAN = re.compile(r'[\u4e00-\u9fff]')
# Comments too, so that quotes inside them do not matter.
TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|r(#*)"(?:.*?)"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', re.S)
texts = json.loads(Path(__file__).with_name('ru.json').read_text())
scripts = texts.pop('@scripts')
left = set()

def token(m):
    t = m[0]
    if t[0] == '/' or not HAN.search(t): return t
    if t.startswith('r#"'):
        for a, b in sorted(scripts.items(), key=lambda p: -len(p[0])): t = t.replace(a, b)
    elif t[1:-1] in texts: return '"' + texts[t[1:-1]] + '"'
    if HAN.search(t): left.add(t[:60])
    return t

def once(s, a, b):
    assert s.count(a) == 1, (s.count(a), a[:80])
    return s.replace(a, b)

root = Path(sys.argv[1])
app = root / 'src/app.rs'; s = app.read_text()
# Its own update would bring the Chinese version back: ours comes with the system.
row = '                                    .child(\n                                        div()\n                                            .h(px(48.0))'
end = '                                    .child(cell_divider())\n'
a = s.rindex(row, 0, s.index('.child("自动检查更新")')); b = s.index(end, s.index('"settings-check-update-btn"')) + len(end)
app.write_text(s[:a] + s[b:])
f = root / 'src/settings.rs'; s = f.read_text()
s = once(s, 'auto_check_updates: true,', 'auto_check_updates: false,'); s = once(s, 's.auto_check_updates = b;', 's.auto_check_updates = b && false;')
f.write_text(s)
# HEIC, the pictures of phones, by the decoder of Windows: wic.rs.
(root / 'src/wic.rs').write_text(Path(__file__).with_name('wic.rs').read_text())
f = root / 'Cargo.toml'; s = f.read_text()
f.write_text(once(s, "[target.'cfg(windows)'.build-dependencies]", """[target.'cfg(windows)'.dependencies]
windows = { version = "0.62", features = ["Win32_Foundation", "Win32_Graphics_Imaging", "Win32_System_Com"] }

[target.'cfg(windows)'.build-dependencies]"""))
f = root / 'src/main.rs'; s = f.read_text(); f.write_text(once(s, 'mod viewer;\n', 'mod viewer;\nmod wic;\n'))
f = root / 'src/scanner.rs'; s = f.read_text(); f.write_text(once(s, '    "pbm", "tga",\n', '    "pbm", "tga", "heic", "heif",\n'))
f = root / 'src/decoder.rs'; s = f.read_text()
s = once(s, """        "svg" | "svgz" => decode_svg(path),
""", """        "svg" | "svgz" => decode_svg(path),
        // Some of them are JPEG inside: phones and messengers rename files.
        "heic" | "heif" => decode_heic(path, proxy_max_edge).or_else(|e| decode_raster(path, &ext, proxy_max_edge).or(Err(e))),
""")
s = once(s, """#[cfg(feature = "jxl")]
fn clamp_to_u8""", """fn decode_heic(path: &Path, proxy_max_edge: Option<u32>) -> Result<DecodedImage, DecodeError> {
    let bad = |message: String| DecodeError::OptionalDecoder { format: "HEIC", message };
    let (w, h, pixels) = crate::wic::decode(path).map_err(|e| bad(e.message()))?;
    let rgba = RgbaImage::from_raw(w, h, pixels).ok_or_else(|| bad("HEIC".to_owned()))?;
    Ok(match proxy_max_edge {
        Some(limit) => DecodedImage::from_rgba_with_proxy(rgba, "HEIC".to_owned(), limit),
        None => DecodedImage::from_rgba(rgba, "HEIC".to_owned()),
    })
}

#[cfg(feature = "jxl")]
fn clamp_to_u8""")
f.write_text(s)
for f in sorted((root / 'src').glob('*.rs')): f.write_text(TOKEN.sub(token, f.read_text()))
print(len(left), 'texts left as they were:', *sorted(left), sep='\n  ')
