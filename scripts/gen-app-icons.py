"""Draws the Jevallene app icon (a glass "J" on a rounded tile) in every theme colour.

Writes, per theme:
  design/logo/themes/<id>.png                       1024 master
  src-tauri/icons/themes/<id>/{32x32,128x128,256x256,512x512}.png + icon.ico
  public/app-icons/<id>.png                         256 px (Settings, setup wizard, Start button)
  public/app-icons/<id>-capsule.png                 256 px, the J alone (the Start button draws its tile in CSS)
and design/logo/jevallene-icon-1024.png (beige master: `npx tauri icon` makes the main icon set from it).
The J geometry matches design/logo/jevallene-icon.svg. Tile colours match the bar themes in src/engine/ThemeEngine.ts.

Usage: python -I scripts/gen-app-icons.py   (needs Pillow + numpy)
"""

from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
CANVAS, SS = 1024, 2  # drawn at 2x, then downsampled for clean edges
SIZES = [32, 128, 256, 512]
THEMES = {
    "beige": "#F0EBE4", "black": "#000000", "cerulean": "#1380A8", "cobalt": "#233C96", "frost": "#E6E6E6",
    "obsidian": "#141414", "orange": "#E46831", "purple": "#461B72", "rose": "#D45077", "teal": "#2C6D6C",
}
# J centre line (1024 space): bar from (662,262) down to (662,612), then a half circle of radius 150 around (512,612).
BAR_X, TOP, ARC_Y, R, STROKE = 662, 262, 612, 150, 150


def hex_rgb(h: str) -> np.ndarray:
    return np.array([int(h[i : i + 2], 16) for i in (1, 3, 5)], dtype=np.float64)


def j_mask(n: int) -> np.ndarray:
    """Coverage (0..1) of the J stroke on an n x n canvas: distance to the centre line < STROKE / 2."""
    k = n / CANVAS
    y, x = (np.mgrid[0:n, 0:n] + 0.5) / k
    d_bar = np.where(y < TOP, np.hypot(x - BAR_X, y - TOP), np.where(y <= ARC_Y, np.abs(x - BAR_X), np.inf))
    ring = np.abs(np.hypot(x - (BAR_X - R), y - ARC_Y) - R)
    d_arc = np.where(y >= ARC_Y, ring, np.inf)
    end = np.hypot(x - (BAR_X - 2 * R), y - ARC_Y)  # round cap where the hook ends
    d = np.minimum(np.minimum(d_bar, d_arc), end)
    return np.clip((STROKE / 2 - d) * k + 0.5, 0, 1)


def tile_mask(n: int) -> np.ndarray:
    k = n / CANVAS
    y, x = (np.mgrid[0:n, 0:n] + 0.5) / k
    half, rad = 496, 218
    qx, qy = np.abs(x - 512) - (half - rad), np.abs(y - 512) - (half - rad)
    d = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - rad
    return np.clip(0.5 - d * k, 0, 1)


def blur(a: np.ndarray, radius: float) -> np.ndarray:
    im = Image.fromarray(np.round(a * 255).astype(np.uint8), "L").filter(ImageFilter.GaussianBlur(radius))
    return np.asarray(im, dtype=np.float64) / 255


def shift(a: np.ndarray, dx: int, dy: int) -> np.ndarray:
    out = np.zeros_like(a)
    h, w = a.shape
    out[max(dy, 0) : h + min(dy, 0), max(dx, 0) : w + min(dx, 0)] = a[max(-dy, 0) : h - max(dy, 0), max(-dx, 0) : w - max(dx, 0)]
    return out


def over(dst: np.ndarray, rgb, alpha: np.ndarray) -> np.ndarray:
    """Premultiplied-free 'source over' of a colour layer onto an RGBA float image (0..1)."""
    rgb = np.broadcast_to(np.asarray(rgb, dtype=np.float64), dst[..., :3].shape)
    a = alpha[..., None]
    out_a = a + dst[..., 3:] * (1 - a)
    out_rgb = (rgb * a + dst[..., :3] * dst[..., 3:] * (1 - a)) / np.maximum(out_a, 1e-6)
    return np.concatenate([out_rgb, out_a], axis=-1)


def glyph(n: int, light_tile: bool) -> np.ndarray:
    """The glass J with its shadow, on transparent (RGBA float)."""
    m = j_mask(n)
    s = n / CANVAS
    y = np.mgrid[0:n, 0:n][0] / n
    img = np.zeros((n, n, 4))
    img = over(img, (0.05, 0.05, 0.08), blur(shift(m, 0, int(26 * s)), 22 * s) * (0.30 if light_tile else 0.45))
    if light_tile:
        body = np.array([0.17, 0.19, 0.25])  # ink glass on pale tiles
        img = over(img, body, m * (0.92 - 0.12 * y))
    else:
        img = over(img, (1, 1, 1), m * (0.40 - 0.12 * y))
    inner = blur(np.clip(m - shift(m, int(10 * s), int(10 * s)), 0, 1), 1.5 * s)  # lit top-left edge
    img = over(img, (1, 1, 1), np.clip(inner * 1.6, 0, 1) * (0.95 if not light_tile else 0.75))
    rim = np.clip(m - blur(m, 7 * s) * 1.0, 0, 1) * 1.8  # thin rim all around
    img = over(img, (1, 1, 1), np.clip(rim, 0, 1) * (0.55 if not light_tile else 0.35))
    x = np.mgrid[0:n, 0:n][1] / n
    lower = np.clip(m - shift(m, -int(8 * s), -int(10 * s)), 0, 1) * np.clip((y - ARC_Y / CANVAS) / 0.12, 0, 1)  # prism on the hook's lower edge
    prism = np.stack([1.0 - 0.3 * x, 0.85 + 0.0 * x, 0.6 + 0.4 * x], axis=-1)
    img = over(img, prism, blur(lower, 1.5 * s) * 0.8)
    return img


def tile(n: int, colour: np.ndarray) -> np.ndarray:
    """Rounded tile with a soft diagonal light (top-left brighter)."""
    y, x = np.mgrid[0:n, 0:n] / (n - 1)
    light = 0.06 * (1 - x - y)
    base = colour / 255
    rgb = np.clip(base + light[..., None] * (0.6 if base.max() < 0.08 else 1.0) + (0.03 if base.max() < 0.02 else 0), 0, 1)
    if base.max() < 0.02:
        rgb = np.clip(base + 0.0 * light[..., None], 0, 1)  # OLED black stays #000
    out = np.zeros((n, n, 4))
    return over(out, rgb, tile_mask(n))


def to_image(a: np.ndarray, size: int) -> Image.Image:
    im = Image.fromarray(np.round(np.clip(a, 0, 1) * 255).astype(np.uint8), "RGBA")
    return im.convert("RGBa").resize((size, size), Image.LANCZOS).convert("RGBA")


def write(theme: str, master: Image.Image, capsule: Image.Image) -> None:
    (ROOT / "design" / "logo" / "themes").mkdir(parents=True, exist_ok=True)
    master.save(ROOT / "design" / "logo" / "themes" / f"{theme}.png")
    folder = ROOT / "src-tauri" / "icons" / "themes" / theme
    folder.mkdir(parents=True, exist_ok=True)
    sized = {n: master.resize((n, n), Image.LANCZOS) for n in SIZES}
    for n, small in sized.items():
        small.save(folder / f"{n}x{n}.png")
    ico = [master.resize((n, n), Image.LANCZOS) for n in (16, 24, 32, 48, 64)] + [sized[256]]
    ico[-1].save(folder / "icon.ico", format="ICO", sizes=[x.size for x in ico], append_images=ico[:-1])
    sized[256].save(ROOT / "public" / "app-icons" / f"{theme}.png")
    capsule.save(ROOT / "public" / "app-icons" / f"{theme}-capsule.png")


def main() -> None:
    n = CANVAS * SS
    m = j_mask(n)
    assert m[int(400 * SS), int(BAR_X * SS)] == 1 and m[int(100 * SS), int(100 * SS)] == 0, "J mask"
    assert m[int((ARC_Y + R) * SS), int((BAR_X - R) * SS)] == 1, "J hook bottom"
    for theme, hx in THEMES.items():
        colour = hex_rgb(hx)
        light_tile = colour.mean() > 180
        g = glyph(n, light_tile)
        full = tile(n, colour)
        full = over(full, g[..., :3], g[..., 3])
        master = to_image(full, CANVAS)
        a = np.asarray(master)[..., 3]
        assert a[0, 0] == 0 and a[512, 512] == 255, f"{theme}: tile"
        write(theme, master, to_image(g, 256))
        if theme == "beige":
            master.save(ROOT / "design" / "logo" / "jevallene-icon-1024.png")
        print(theme, hx)


if __name__ == "__main__":
    main()
