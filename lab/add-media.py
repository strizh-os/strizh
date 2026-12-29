#!/usr/bin/env python3
"""Pictures for a package of the catalogue: add-media.py ID ICON [SCREENSHOT...]

They become webp files named by their own sha256, so the signed list, which names them, vouches for them too."""
import hashlib, io, json, pathlib, sys
from PIL import Image

HOME = pathlib.Path.home() / "projects/strizh-catalog"


def keep(im, **how):
    b = io.BytesIO(); im.save(b, "WEBP", method=6, **how); name = hashlib.sha256(b.getvalue()).hexdigest()
    (HOME / "media" / f"{name}.webp").write_bytes(b.getvalue()); return name


def icon(path):
    im = Image.open(path)
    if im.format == "ICO": im.size = max(im.info["sizes"])
    im = im.convert("RGBA")
    # A picture that fills its square gets the round corners of its neighbours by the page; the others get no empty edges.
    if box := im.getchannel("A").getbbox(): im = im.crop(box)
    side = max(im.size); square = Image.new("RGBA", (side, side)); square.paste(im, ((side - im.width) // 2, (side - im.height) // 2))
    return keep(square.resize((128, 128), Image.LANCZOS), quality=90)


def shot(path):
    im = Image.open(path).convert("RGB"); im.thumbnail((1280, 800), Image.LANCZOS); return keep(im, quality=80)


def main():
    f = HOME / "packages" / f"{sys.argv[1]}.json"; p = json.loads(f.read_text("utf-8"))
    p["icon"] = icon(sys.argv[2])
    if sys.argv[3:]: p["shots"] = [shot(s) for s in sys.argv[3:]]
    f.write_text(json.dumps(p, ensure_ascii=False, indent=2) + "\n", "utf-8"); print(p["id"], len(p.get("shots", [])))


if __name__ == "__main__": main()
