#!/usr/bin/env python3
"""Regenerate the AI Coordinator nuclear icon set + asset manifest.

Draws a new reactor-core / atom mark (deep reactor-black, neon reactor
green + cyan glow, amber satellite) at every size the app, browser
extension, website and fastlane metadata need, and writes them base64
into scripts/ai-coordinator-icons.json. Binary icons cannot be pushed
through the text-only GitHub connector, so scripts/generate-icons.mjs
materializes them at build time.

Provider logos and notification sounds are preserved as-is: they are
read from disk and folded into the same manifest (run
`node scripts/generate-icons.mjs` first on a fresh clone so they exist).
Requires Pillow: pip install pillow
"""
import base64, io, json, math, struct
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
S = 1024  # master canvas
GREEN = (57, 255, 160, 255)
CYAN = (34, 230, 255, 255)
AMBER = (255, 183, 40, 255)
CORE = (230, 255, 240, 255)


def atom_layer(scale=1.0):
    """Transparent layer with the reactor-core atom mark."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    c = S / 2
    R = 360 * scale
    # outer reactor ring + dashed containment ring
    d.ellipse([c - R, c - R, c + R, c + R], outline=GREEN, width=int(14 * scale))
    r2 = R * 0.86
    for a in range(0, 360, 12):
        d.arc([c - r2, c - r2, c + r2, c + r2], a, a + 6, fill=(34, 230, 255, 170), width=int(6 * scale))
    # three electron orbits
    for i, (ang, col) in enumerate([(0, GREEN), (60, CYAN), (120, (120, 255, 210, 255))]):
        orb = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        od = ImageDraw.Draw(orb)
        rx, ry = R * 0.92, R * 0.36
        od.ellipse([c - rx, c - ry, c + rx, c + ry], outline=col, width=int(13 * scale))
        # satellite electron on this orbit
        t = math.radians(35 + i * 120)
        ex, ey = c + rx * math.cos(t), c + ry * math.sin(t)
        er = (30 if i == 0 else 24) * scale
        od.ellipse([ex - er, ey - er, ex + er, ey + er], fill=AMBER if i == 0 else col)
        img.alpha_composite(orb.rotate(ang, resample=Image.BICUBIC, center=(c, c)))
    d = ImageDraw.Draw(img)
    # glowing core
    for r, a in [(150, 40), (112, 70), (80, 120)]:
        rr = r * scale
        d.ellipse([c - rr, c - rr, c + rr, c + rr], fill=(57, 255, 160, a))
    rr = 58 * scale
    d.ellipse([c - rr, c - rr, c + rr, c + rr], fill=CORE)
    rr = 26 * scale
    d.ellipse([c - rr, c - rr, c + rr, c + rr], fill=(4, 40, 24, 255))
    return img.filter(ImageFilter.GaussianBlur(0.6))


def background():
    img = Image.new("RGBA", (S, S), (2, 16, 10, 255))
    d = ImageDraw.Draw(img)
    for band in range(32):  # banded reactor gradient (compresses well)
        t = band / 31
        d.rectangle([0, band * S // 32, S, (band + 1) * S // 32],
                    fill=(int(2 + 2 * t), int(18 - 6 * t), int(10 + 22 * t), 255))
    for x in range(0, S, 64):  # fine grid
        d.line([(x, 0), (x, S)], fill=(57, 255, 160, 16), width=1)
        d.line([(0, x), (S, x)], fill=(57, 255, 160, 16), width=1)
    # angular corner ticks
    L, m, w = 110, 42, 12
    for (x, y, dx, dy) in [(m, m, 1, 1), (S - m, m, -1, 1), (m, S - m, 1, -1), (S - m, S - m, -1, -1)]:
        d.line([(x, y), (x + dx * L, y)], fill=CYAN, width=w)
        d.line([(x, y), (x, y + dy * L)], fill=CYAN, width=w)
    return img


FULL = background(); FULL.alpha_composite(atom_layer())
ROUNDED = FULL.copy()
mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([0, 0, S, S], radius=int(S * 0.22), fill=255)
ROUNDED.putalpha(mask)
ROUND = FULL.copy()
mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).ellipse([0, 0, S, S], fill=255)
ROUND.putalpha(mask)
FG = atom_layer(scale=0.72)  # android adaptive foreground (transparent)


def png(img, size, rgba=False):
    buf = io.BytesIO()
    im = img.resize((size, size), Image.LANCZOS)
    if rgba:
        # Tauri requires RGBA PNG icons; do not quantize to palette mode.
        im.convert("RGBA").save(buf, "PNG", optimize=True)
    else:
        im.quantize(colors=256, method=Image.FASTOCTREE).save(buf, "PNG", optimize=True)
    return buf.getvalue()


def ico():
    buf = io.BytesIO()
    FULL.resize((256, 256), Image.LANCZOS).save(
        buf, "ICO", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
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


manifest = {}
def add(rel, data): manifest[rel] = base64.b64encode(data).decode()

for n in (32, 64, 128):
    add(f"browser-extension/icons/{n}.png", png(ROUNDED, n))
add("fastlane/metadata/android/en-US/images/icon.png", png(FULL, 512))
add("public/ai-coordinator-logo.png", png(ROUNDED, 512))
add("public/ai-coordinator-logo-rounded.png", png(ROUNDED, 512))
add("public/apple-touch-icon.png", png(FULL, 180))
add("public/favicon.ico", ico())
add("favicon.ico", ico())
add("website/favicon.ico", ico())
add("website/apple-touch-icon.png", png(FULL, 180))
add("website/assets/app-logo.png", png(ROUNDED, 512))
for name, size in [("32x32", 32), ("64x64", 64), ("128x128", 128), ("128x128@2x", 256),
                   ("Square30x30Logo", 30), ("Square44x44Logo", 44), ("Square71x71Logo", 71),
                   ("Square89x89Logo", 89), ("Square107x107Logo", 107), ("Square142x142Logo", 142),
                   ("Square150x150Logo", 150), ("Square284x284Logo", 284), ("Square310x310Logo", 310),
                   ("StoreLogo", 50), ("icon", 512)]:
    add(f"src-tauri/icons/{name}.png", png(FULL, size, rgba=name in ("32x32","128x128","128x128@2x")))
add("src-tauri/icons/icon.ico", ico())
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
