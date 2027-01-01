#!/usr/bin/env python3
"""Regenerate the AI Coordinator logo, icon set and asset manifest.

The mark is the app's idea in one picture: a star is a fusion reactor. Six
gold fuel cells stand around a white-hot core, the blue of Cherenkov light
spreads behind them, and one planet circles on its orbit.

One description of that drawing (the constants below) gives both the SVG
logos and every PNG/ICO/ICNS size that the app, browser extension, website
and fastlane metadata need. The SVGs are written in place. The binary files
go base64 into scripts/ai-coordinator-icons.json, because binary icons cannot
be pushed through the text-only GitHub connector; scripts/generate-icons.mjs
materializes them at build time.

Provider logos and notification sounds are preserved as-is: they are
read from disk and folded into the same manifest (run
`node scripts/generate-icons.mjs` first on a fresh clone so they exist).
Requires Pillow: pip install pillow
"""
import base64, io, json, math, struct
from pathlib import Path
from PIL import Image, ImageColor, ImageDraw

ROOT = Path(__file__).resolve().parent.parent

# --- The drawing, in units of a 512 square --------------------------------
C = 256                       # centre
CELL_R, CELL_FILL = 62, 0.87  # hexagon corner radius, and the part that is not gap
GOLD = ["#ffe2a0", "#ffcf70", "#f3b646", "#ffcf70", "#f3b646", "#e0a035"]  # clockwise from the top
ORBIT = (224, 84, -30)        # half width, half height, tilt in degrees
ORBIT_W, GAP_W = 14, 31       # line, and the dark gap that lifts it off the core
PLANET_AT, PLANET_R, PLANET_GAP = -28, 28, 9
STAR_R, GLOW_R = 60, 232
BLUE, GAP = "#7fd4ff", "#071027"
SKY = [(0, "#123a78"), (0.55, "#0a1534"), (1, "#050816")]
SKY_R = 369
GLOW = [(0, "#8fdcff", 0.95), (0.55, "#3fa9f5", 0.42), (1, "#3fa9f5", 0)]
STAR = [(0, "#ffffff", 1), (0.5, "#ffffff", 1), (1, "#ffffff", 0)]
DUST = [(96, 112, 6), (150, 66, 3.5), (424, 404, 6), (372, 452, 3.5), (66, 212, 3.5)]
ANDROID_BG = "#0a1534"


def cells():
    for i, color in enumerate(GOLD):
        a = math.radians(60 * i - 90)
        x, y = C + math.sqrt(3) * CELL_R * math.cos(a), C + math.sqrt(3) * CELL_R * math.sin(a)
        r = CELL_R * CELL_FILL
        yield [(x + r * math.cos(math.radians(60 * k)), y + r * math.sin(math.radians(60 * k))) for k in range(6)], color


def on_orbit(degrees):
    a, b, tilt = ORBIT
    t, c, s = math.radians(degrees), math.cos(math.radians(tilt)), math.sin(math.radians(tilt))
    x, y = a * math.cos(t), b * math.sin(t)
    return C + x * c - y * s, C + x * s + y * c


# --- SVG -------------------------------------------------------------------
def svg(square=True):
    """square=False leaves out the ground: the foreground of Android's adaptive icon."""
    stops = lambda g: "".join(f'<stop offset="{o}" stop-color="{c}" stop-opacity="{a}"/>' for o, c, a in g)
    half = lambda t0, t1: "M{:.1f} {:.1f}".format(*on_orbit(t0)) + "A{} {} {} 0 1 ".format(*ORBIT) + "{:.1f} {:.1f}".format(*on_orbit(t1))
    px, py = on_orbit(PLANET_AT)
    ground = [
        '  <rect width="512" height="512" rx="112" fill="url(#sky)"/>',
        '  <g fill="#dbe7ff">' + "".join(f'<circle cx="{x}" cy="{y}" r="{r}"/>' for x, y, r in DUST) + "</g>",
    ] if square else []
    return "\n".join([
        '<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512" role="img" aria-label="AI Coordinator">',
        "  <defs>",
        f'    <radialGradient id="sky" gradientUnits="userSpaceOnUse" cx="{C}" cy="{C}" r="{SKY_R}">{stops([(o, c, 1) for o, c in SKY])}</radialGradient>',
        f'    <radialGradient id="glow">{stops(GLOW)}</radialGradient>',
        f'    <radialGradient id="star">{stops(STAR)}</radialGradient>',
        "  </defs>",
        *ground,
        *([] if square else [f'  <g transform="translate({C} {C}) scale(0.72) translate(-{C} -{C})">']),
        f'  <circle cx="{C}" cy="{C}" r="{GLOW_R}" fill="url(#glow)"/>',
        f'  <path d="{half(180, 360)}" fill="none" stroke="{BLUE}" stroke-opacity="0.5" stroke-width="{ORBIT_W}"/>',
        *['  <polygon points="{}" fill="{}"/>'.format(" ".join(f"{x:.1f},{y:.1f}" for x, y in p), c) for p, c in cells()],
        f'  <circle cx="{C}" cy="{C}" r="{STAR_R}" fill="url(#star)"/>',
        f'  <path d="{half(0, 180)}" fill="none" stroke="{GAP}" stroke-width="{GAP_W}"/>',
        f'  <path d="{half(0, 180)}" fill="none" stroke="{BLUE}" stroke-width="{ORBIT_W}" stroke-linecap="round"/>',
        f'  <circle cx="{px:.1f}" cy="{py:.1f}" r="{PLANET_R + PLANET_GAP}" fill="{GAP}"/>',
        f'  <circle cx="{px:.1f}" cy="{py:.1f}" r="{PLANET_R}" fill="{BLUE}"/>',
        *([] if square else ["  </g>"]),
        "</svg>",
    ]) + "\n"


# --- PNG: the same drawing, four times oversampled ---------------------------
K = 4
S = 512 * K
rgba = lambda color, alpha=1.0: (*ImageColor.getrgb(color), round(255 * alpha))


def radial(radius, stops):
    """Square image, 2*radius wide, filled with a radial gradient. stops: (offset, color, alpha)."""
    at = []
    for i in range(256):
        o = min(1, i / 181)  # Pillow's gradient reaches 181 at the middle of an edge, 255 in the corners
        for (o0, c0, a0), (o1, c1, a1) in zip(stops, stops[1:]):
            if o <= o1:
                t = (o - o0) / (o1 - o0)
                at.append([round(p + (q - p) * t) for p, q in zip(rgba(c0, a0), rgba(c1, a1))])
                break
    size = round(2 * radius * K)
    dist = Image.radial_gradient("L").resize((size, size), Image.BICUBIC)
    return Image.merge("RGBA", [dist.point([v[ch] for v in at]) for ch in range(4)])


def paste(img, layer):
    at = (S - layer.width) // 2
    full = Image.new("RGBA", (S, S))
    full.paste(layer, (at, at))
    img.alpha_composite(full)


def half_orbit(t0, t1, width, fill, caps=False):
    """The line as one filled shape: its outer edge out, its inner edge back."""
    layer = Image.new("RGBA", (S, S))
    d = ImageDraw.Draw(layer)
    a, b, tilt = ORBIT
    r, outer, inner = width * K / 2, [], []
    for i in range(721):
        degrees = t0 + (t1 - t0) * i / 720
        x, y = (v * K for v in on_orbit(degrees))
        t = math.radians(degrees)
        across = math.atan2(a * math.sin(t), b * math.cos(t)) + math.radians(tilt)
        dx, dy = r * math.cos(across), r * math.sin(across)
        outer.append((x + dx, y + dy))
        inner.append((x - dx, y - dy))
        if caps and i in (0, 720):
            d.ellipse([x - r, y - r, x + r, y + r], fill=fill)
    d.polygon(outer + inner[::-1], fill=fill)
    return layer


def mark(orbit=True):
    """The mark on a clear ground. Without the orbit it stays readable at 16-24 px."""
    img = Image.new("RGBA", (S, S))
    paste(img, radial(GLOW_R, GLOW))
    if orbit:
        img.alpha_composite(half_orbit(180, 360, ORBIT_W, rgba(BLUE, 0.5)))
    d = ImageDraw.Draw(img)
    for points, color in cells():
        d.polygon([(x * K, y * K) for x, y in points], fill=rgba(color))
    paste(img, radial(STAR_R, STAR))
    if orbit:
        img.alpha_composite(half_orbit(0, 180, GAP_W, rgba(GAP)))
        img.alpha_composite(half_orbit(0, 180, ORBIT_W, rgba(BLUE), caps=True))
        d = ImageDraw.Draw(img)
        x, y = (v * K for v in on_orbit(PLANET_AT))
        for r, color in ((PLANET_R + PLANET_GAP, GAP), (PLANET_R, BLUE)):
            d.ellipse([x - r * K, y - r * K, x + r * K, y + r * K], fill=rgba(color))
    return img


def scaled(layer, factor):
    size = round(S * factor)
    small = layer.resize((size, size), Image.LANCZOS)
    img = Image.new("RGBA", (S, S))
    at = (S - size) // 2
    if at >= 0:
        img.paste(small, (at, at))
    else:
        img.paste(small.crop((-at, -at, S - at, S - at)))
    return img


def on_sky(layer, dust=True):
    img = Image.new("RGBA", (S, S), rgba(SKY[-1][1]))
    sky = radial(SKY_R, [(o, c, 1) for o, c in SKY])
    at = (sky.width - S) // 2
    img.paste(sky.crop((at, at, at + S, at + S)))
    d = ImageDraw.Draw(img)
    for x, y, r in DUST if dust else ():
        d.ellipse([(x - r) * K, (y - r) * K, (x + r) * K, (y + r) * K], fill=(219, 231, 255, 255))
    img.alpha_composite(layer)
    return img


def cut(img, shape):
    mask = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(mask)
    if shape == "round":
        d.ellipse([0, 0, S - 1, S - 1], fill=255)
    else:
        d.rounded_rectangle([0, 0, S - 1, S - 1], radius=112 * K, fill=255)
    out = img.copy()
    out.putalpha(mask)
    return out


MARK = mark()
FULL = on_sky(MARK)
SMALL = on_sky(scaled(mark(orbit=False), 1.3), dust=False)  # for 24 px and less
ROUNDED = cut(FULL, "rounded")
ROUND = cut(FULL, "round")
FG = scaled(MARK, 0.72)  # android adaptive foreground: stays inside the safe zone


def sized(img, size):
    return (SMALL if img is FULL and size <= 24 else img).resize((size, size), Image.LANCZOS)


def png(img, size, rgba=False):
    """Sky and glow are one circular gradient, so 256 well chosen colours show it without bands."""
    out = sized(img, size)
    if not rgba:  # Tauri requires RGBA PNG icons; do not quantize those to palette mode.
        alpha = out.getchannel("A")
        out = out.convert("RGB").quantize(256, method=Image.MEDIANCUT, kmeans=1)
        if alpha.getextrema()[0] < 255:
            out = out.convert("RGB")
            out.putalpha(alpha)
    buf = io.BytesIO()
    out.save(buf, "PNG", optimize=True)
    return buf.getvalue()


def ico():
    sizes = [16, 24, 32, 48, 64, 128, 256]
    buf = io.BytesIO()
    sized(FULL, 256).save(buf, "ICO", sizes=[(n, n) for n in sizes], append_images=[sized(FULL, n) for n in sizes[:-1]])
    return buf.getvalue()


def icns():
    # Minimal ICNS container of PNG chunks (ic07=128, ic08=256, ic09=512, ic10=1024, ic11=32@2x, ic12=64@2x, ic13=256@2x, ic14=512@2x)
    chunks = [(b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024),
              (b"ic11", 64), (b"ic12", 128)]
    body = b""
    for tag, size in chunks:
        data = png(FULL, size)
        body += tag + struct.pack(">I", len(data) + 8) + data
    return b"icns" + struct.pack(">I", len(body) + 8) + body


# --- Output ------------------------------------------------------------------
for rel in ("public/logos/app-logo.svg", "public/logos/ai-coordinator-logo.svg", "website/assets/app-logo.svg"):
    (ROOT / rel).write_text(svg())
(ROOT / "src-tauri/icons/android-foreground.svg").write_text(svg(square=False))
(ROOT / "src-tauri/icons/icon.json").write_text(json.dumps({
    "default": "../../public/logos/app-logo.svg",
    "bg_color": ANDROID_BG,
    "android_fg": "android-foreground.svg",
}, indent=2) + "\n")
(ROOT / "src-tauri/icons/android/values/ic_launcher_background.xml").write_text(
    '<?xml version="1.0" encoding="utf-8"?>\n<resources>\n'
    f'  <color name="ic_launcher_background">{ANDROID_BG}</color>\n</resources>\n')

manifest = {}
def add(rel, data): manifest[rel] = base64.b64encode(data).decode()

ICO = ico()
LOGO = png(ROUNDED, 512)
for n in (32, 64, 128):
    add(f"browser-extension/icons/{n}.png", png(ROUNDED, n))
add("fastlane/metadata/android/en-US/images/icon.png", png(FULL, 512))
add("public/ai-coordinator-logo.png", LOGO)
add("public/ai-coordinator-logo-rounded.png", LOGO)
add("public/apple-touch-icon.png", png(FULL, 180))
add("public/favicon.ico", ICO)
add("favicon.ico", ICO)
add("website/favicon.ico", ICO)
add("website/apple-touch-icon.png", png(FULL, 180))
add("website/assets/app-logo.png", LOGO)
for name, size in [("32x32", 32), ("64x64", 64), ("128x128", 128), ("128x128@2x", 256),
                   ("Square30x30Logo", 30), ("Square44x44Logo", 44), ("Square71x71Logo", 71),
                   ("Square89x89Logo", 89), ("Square107x107Logo", 107), ("Square142x142Logo", 142),
                   ("Square150x150Logo", 150), ("Square284x284Logo", 284), ("Square310x310Logo", 310),
                   ("StoreLogo", 50), ("icon", 512)]:
    add(f"src-tauri/icons/{name}.png", png(FULL, size, rgba=name in ("32x32", "128x128", "128x128@2x")))
add("src-tauri/icons/icon.ico", ICO)
add("src-tauri/icons/icon.icns", icns())
for dpi, size, fg in [("mdpi", 48, 108), ("hdpi", 72, 162), ("xhdpi", 96, 216),
                      ("xxhdpi", 144, 324), ("xxxhdpi", 192, 432)]:
    add(f"src-tauri/icons/android/mipmap-{dpi}/ic_launcher.png", png(FULL, size))
    add(f"src-tauri/icons/android/mipmap-{dpi}/ic_launcher_round.png", png(ROUND, size))
    add(f"src-tauri/icons/android/mipmap-{dpi}/ic_launcher_foreground.png", png(FG, fg))
for name, size in [("AppIcon-20x20@1x", 20), ("AppIcon-20x20@2x", 40), ("AppIcon-20x20@2x-1", 40),
                   ("AppIcon-20x20@3x", 60), ("AppIcon-29x29@1x", 29), ("AppIcon-29x29@2x", 58),
                   ("AppIcon-29x29@2x-1", 58), ("AppIcon-29x29@3x", 87), ("AppIcon-40x40@1x", 40),
                   ("AppIcon-40x40@2x", 80), ("AppIcon-40x40@2x-1", 80), ("AppIcon-40x40@3x", 120),
                   ("AppIcon-512@2x", 1024), ("AppIcon-60x60@2x", 120), ("AppIcon-60x60@3x", 180),
                   ("AppIcon-76x76@1x", 76), ("AppIcon-76x76@2x", 152), ("AppIcon-83.5x83.5@2x", 167)]:
    add(f"src-tauri/icons/ios/{name}.png", png(FULL, size))

# Preserved provider logos + sounds (binary, folded in so a text-only
# push still rebuilds the full app).
PRESERVED = [f"public/logos/{n}.png" for n in ("cue", "dot", "muse", "xiaodou")] + \
            [f"website/assets/{n}.png" for n in ("cue", "dot", "muse", "xiaodou")] + \
            [f"public/sounds/{n}.mp3" for n in ("crystal", "marimba", "piano", "pop")]
for rel in PRESERVED:
    p = ROOT / rel
    if not p.exists() and rel.startswith("website/"):
        p = ROOT / "public/logos" / Path(rel).name  # same provider logo
    if p.exists():
        add(rel, p.read_bytes())
    else:
        print(f"WARNING missing preserved asset: {rel}")

out = ROOT / "scripts/ai-coordinator-icons.json"
out.write_text(json.dumps(manifest, indent=1, sort_keys=True) + "\n")
print(f"{len(manifest)} files -> {out} ({out.stat().st_size} bytes)")
