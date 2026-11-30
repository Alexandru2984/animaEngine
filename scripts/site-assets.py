#!/usr/bin/env python3
"""Pictures for animaengine.eu, made from the app's own drawing code, into
build/site-assets/ (not kept in git; run again to make them). The site
itself lives in its own repository (animaEngine_website); these are what
only this one can draw:

  characters/  each built-in character standing at 512 px and asleep;
               256 px animated WebP of it standing, walking, falling and
               held (10 frames a second, looping); the same frames in a
               row as a sprite sheet for CSS `steps(12)`; and the ten, and
               the five of the first run, side by side
  icons/       favicon.ico and .svg, PNGs 16–1024, the Apple touch icon,
               a maskable icon and a site.webmanifest to start from
  press/       the logo and a wordmark for light and dark backgrounds, a
               README; and the same with the characters as press-kit.zip

Every file is checked to be under 25 MB, a Cloudflare Pages file's limit.

    scripts/site-assets.py [out-dir]
"""
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

REPO = Path(__file__).resolve().parent.parent
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "build" / "site-assets"
CHARACTERS = ["ghost", "slime", "heart", "star", "cat", "bunny", "frog", "robot", "cloud", "mushroom"]
FIRST_RUN = ["ghost", "slime", "heart", "star", "cat"]
LOOPS = ["idle", "walk", "fall", "drag"]
FPS = 10
LIMIT = 25 * 1000 * 1000
FONT_DIR = Path("/usr/share/fonts")
LATIN_BOLD = FONT_DIR / "truetype/noto/NotoSans-Bold.ttf"
# The wordmark's text, on light and on dark backgrounds: the website's
# text colours.
TEXT_ON_LIGHT = "#1d1a29"
TEXT_ON_DARK = "#ece9f6"


def run(*cmd, **kw):
    subprocess.run(cmd, check=True, **kw)


def frames(root, name, state):
    folder = root / name / state
    return [Image.open(p).convert("RGBA") for p in sorted(folder.glob("*.png"))]


def save_png(image, path):
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path, optimize=True)


# ── characters ──────────────────────────────────────────────────────────

def characters(big, small):
    out = OUT / "characters"
    for name in CHARACTERS:
        save_png(frames(big, name, "idle")[0], out / f"{name}.png")
        save_png(frames(big, name, "sleep")[0], out / f"{name}-sleep.png")
        for state in LOOPS:
            loop = frames(small, name, state)
            loop[0].save(out / f"{name}-{state}.webp", save_all=True, append_images=loop[1:],
                         duration=1000 // FPS, loop=0, lossless=True, method=4)
            w, h = loop[0].size
            sheet = Image.new("RGBA", (w * len(loop), h))
            for i, frame in enumerate(loop):
                sheet.alpha_composite(frame, (i * w, 0))
            save_png(sheet, out / f"{name}-{state}-sheet.png")
    for label, names in (("all", CHARACTERS), ("first-run", FIRST_RUN)):
        stills = [frames(big, n, "idle")[0] for n in names]
        w, h = stills[0].size
        group = Image.new("RGBA", (w * len(stills), h))
        for i, still in enumerate(stills):
            group.alpha_composite(still, (i * w, 0))
        save_png(group, out / f"group-{label}.png")


# ── icons ───────────────────────────────────────────────────────────────

ICON_SVG = REPO / "data" / "anima-engine.svg"


def icon_variant(full_bleed, ghost_scale):
    """The icon's SVG with its badge's corners square and what is drawn on
    it scaled about the centre: for a maskable icon, and for iOS, which
    rounds the corners itself and fills what is transparent with black."""
    svg = ICON_SVG.read_text()
    if full_bleed:
        svg = svg.replace('rx="56" ry="56"', 'rx="0" ry="0"')
    marks = [m.end() for m in re.finditer(r'<rect width="256" height="256"[^>]*/>', svg)]
    if ghost_scale != 1 and marks:
        cut, end = marks[-1], svg.rindex("</svg>")
        svg = (svg[:cut] + f'<g transform="translate(128 128) scale({ghost_scale}) translate(-128 -128)">'
               + svg[cut:end] + "</g>" + svg[end:])
    return svg


def render_svg(svg_text, size):
    with tempfile.NamedTemporaryFile("w", suffix=".svg", delete=False) as f:
        f.write(svg_text)
    try:
        png = subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), f.name],
                             check=True, capture_output=True).stdout
    finally:
        os.unlink(f.name)
    return Image.open(io.BytesIO(png)).convert("RGBA")


def icons():
    out = OUT / "icons"
    out.mkdir(parents=True, exist_ok=True)
    shutil.copy(ICON_SVG, out / "icon.svg")
    plain = ICON_SVG.read_text()
    for size in (16, 32, 48, 64, 96, 128, 192, 256, 512, 1024):
        save_png(render_svg(plain, size), out / f"icon-{size}.png")
    render_svg(plain, 256).save(out / "favicon.ico", sizes=[(16, 16), (32, 32), (48, 48)])
    save_png(render_svg(icon_variant(True, 1), 180), out / "apple-touch-icon.png")
    # Maskable: the ghost inside the middle 80 % a launcher may crop to.
    save_png(render_svg(icon_variant(True, 0.72), 512), out / "icon-maskable-512.png")
    manifest = {
        "name": "animaEngine",
        "short_name": "animaEngine",
        "icons": [
            {"src": "/icons/icon-192.png", "sizes": "192x192", "type": "image/png"},
            {"src": "/icons/icon-512.png", "sizes": "512x512", "type": "image/png"},
            {"src": "/icons/icon-maskable-512.png", "sizes": "512x512", "type": "image/png",
             "purpose": "maskable"},
        ],
        "theme_color": "#6b4fd8",
        "background_color": "#15131d",
        "display": "browser",
    }
    (out / "site.webmanifest").write_text(json.dumps(manifest, indent=2) + "\n")


# ── press kit ───────────────────────────────────────────────────────────

def wordmark(text_colour, h=400):
    """The icon `h` tall and the name beside it, as wide as they are."""
    face = ImageFont.truetype(str(LATIN_BOLD), int(h * 0.5))
    box = ImageDraw.Draw(Image.new("RGBA", (1, 1))).textbbox((0, 0), "animaEngine", font=face)
    gap = h // 6
    im = Image.new("RGBA", (h + gap + box[2] + h // 10, h), (0, 0, 0, 0))
    im.alpha_composite(render_svg(ICON_SVG.read_text(), h), (0, 0))
    ImageDraw.Draw(im).text((h + gap, (h - (box[3] - box[1])) // 2 - box[1]), "animaEngine",
                            font=face, fill=text_colour)
    return im.crop(im.getbbox())


def press():
    out = OUT / "press"
    (out / "logo").mkdir(parents=True, exist_ok=True)
    shutil.copy(ICON_SVG, out / "logo" / "icon.svg")
    save_png(render_svg(ICON_SVG.read_text(), 1024), out / "logo" / "icon-1024.png")
    save_png(wordmark(TEXT_ON_LIGHT), out / "logo" / "wordmark-on-light.png")
    save_png(wordmark(TEXT_ON_DARK), out / "logo" / "wordmark-on-dark.png")
    (out / "README.md").write_text("""# animaEngine press kit

- `logo/icon.svg`, `logo/icon-1024.png` — the app's icon.
- `logo/wordmark-on-light.png`, `logo/wordmark-on-dark.png` — the icon and
  the name, for light and for dark backgrounds.
- `../characters/` — the built-in characters, standing and asleep, and
  animated.

Website: https://animaengine.eu — source: https://github.com/Alexandru2984/animaEngine
""")
    with zipfile.ZipFile(OUT / "press-kit.zip", "w", zipfile.ZIP_DEFLATED) as z:
        for path in sorted(out.rglob("*")):
            if path.is_file():
                z.write(path, Path("press") / path.relative_to(out))
        for name in CHARACTERS:
            for suffix in ("", "-sleep"):
                p = OUT / "characters" / f"{name}{suffix}.png"
                z.write(p, Path("characters") / p.name)


# ── index and the size limit ────────────────────────────────────────────

def index():
    rows, too_big, total = [], [], 0
    for path in sorted(OUT.rglob("*")):
        if path.is_file() and path.name not in ("INDEX.md", "README.md"):
            size = path.stat().st_size
            total += size
            rows.append(f"| `{path.relative_to(OUT)}` | {size / 1000:,.1f} kB |")
            if size >= LIMIT:
                too_big.append(path)
    (OUT / "INDEX.md").write_text("# Site assets\n\nMade by `scripts/site-assets.py`.\n\n"
                                  "| File | Size |\n|---|---|\n" + "\n".join(rows)
                                  + f"\n\n{len(rows)} files, {total / 1e6:,.1f} MB in all.\n")
    return len(rows), total, too_big


README = """# animaEngine — site assets

Made by `scripts/site-assets.py` in the app's repository (characters,
icons, press) and recorded on the test rig (clips, screenshots). Every file is under 25 MB.
`INDEX.md` lists them with their sizes.

## Clips

WebM first, MP4 for the browsers that want it; the poster shows until it
plays. No sound, so they may autoplay:

```html
<video autoplay muted loop playsinline poster="/clips/tap-poster.jpg" width="1280" height="720">
  <source src="/clips/tap-720p.webm" type="video/webm">
  <source src="/clips/tap.mp4" type="video/mp4">
</video>
```

`desktop` — they walk and float; `tap` — the cat and the heart tapped;
`pickup` — the cat held in edit mode and let fall; `sleep` — a minute away,
they doze, and wake.

## A character walking across the page

`characters/<name>-walk-sheet.png` is the walk's 12 frames in a row, 256 px
each; shown at 128 px for a sharp HiDPI picture:

```html
<div class="walker" aria-hidden="true"></div>
```
```css
.walker {
  width: 128px; height: 128px;
  background: url(/characters/cat-walk-sheet.png) 0 0 / 1536px 128px;
  animation: walk-frames 1.2s steps(12) infinite, walk-across 18s linear infinite;
  position: absolute; bottom: 0;
}
@keyframes walk-frames { to { background-position: -1536px 0; } }
@keyframes walk-across { from { left: -128px; } to { left: 100%; } }
@media (prefers-reduced-motion: reduce) { .walker { animation: none; } }
```

Or, simpler, `<img src="/characters/cat-walk.webp" width="128" height="128" alt="">`
— the animated WebP plays by itself.

## Icons

```html
<link rel="icon" href="/icons/favicon.ico" sizes="48x48">
<link rel="icon" href="/icons/icon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/icons/apple-touch-icon.png">
<link rel="manifest" href="/icons/site.webmanifest">
```
"""


def main():
    # What this script makes, made again; the clips and screenshots, which
    # are recorded, are kept.
    OUT.mkdir(parents=True, exist_ok=True)
    for part in ("characters", "icons", "press"):
        shutil.rmtree(OUT / part, ignore_errors=True)
    (OUT / "press-kit.zip").unlink(missing_ok=True)
    (OUT / "README.md").write_text(README)
    run("cargo", "build", "--release", "--locked", "--example", "site_pictures", cwd=REPO)
    example = REPO / "target" / "release" / "examples" / "site_pictures"
    with tempfile.TemporaryDirectory() as tmp:
        big, small = Path(tmp) / "512", Path(tmp) / "256"
        run(str(example), str(big), "4")
        run(str(example), str(small), "2")
        characters(big, small)
        icons()
        press()
    count, total, too_big = index()
    print(f"{count} files, {total / 1e6:.1f} MB in {OUT}")
    if too_big:
        sys.exit("over 25 MB: " + ", ".join(str(p) for p in too_big))


if __name__ == "__main__":
    main()
