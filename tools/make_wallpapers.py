#!/usr/bin/env python3
"""Makes the built-in wallpapers in assets/wallpapers/.

Each is two pictures, put together by the program at the screen's own resolution
(src/wallpaper.rs), so they stay sharp on any screen, Retina and 4K included:

    <name>-tile.png   the fine grain: a seamless grey tile, drawn one pixel to one screen pixel
                      and repeated; 128 leaves the colour as it is, lighter or darker shades it
    <name>-broad.jpg  the colour and the large shapes (mottling, darkened edges, stains), with no
                      fine detail, so it can be stretched to any size without looking blurred

    python3 tools/make_wallpapers.py

Everything is made from numbers here (no photos), so the pictures are Gilded Roots' own.
"""
import os

import numpy as np
from PIL import Image, ImageFilter
from scipy.spatial import cKDTree

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "assets", "wallpapers")
N = 1024  # tile size
rng = np.random.default_rng(1850)


def periodic_noise(n, period, octaves, seed):
    """Smooth value noise that repeats every n pixels, summed over octaves (fBm), -1..1."""
    r = np.random.default_rng(seed)
    total = np.zeros((n, n))
    amp, norm = 1.0, 0.0
    p = period
    for _ in range(octaves):
        g = r.uniform(-1, 1, (p, p))
        # cosine-interpolated upsample of a p x p grid that wraps
        x = np.arange(n) * p / n
        i0 = np.floor(x).astype(int)
        f = x - i0
        f = (1 - np.cos(f * np.pi)) / 2
        i1 = (i0 + 1) % p
        rows = g[i0][:, i0] * (1 - f)[None, :] + g[i0][:, i1] * f[None, :]
        rows2 = g[i1][:, i0] * (1 - f)[None, :] + g[i1][:, i1] * f[None, :]
        total += amp * (rows * (1 - f)[:, None] + rows2 * f[:, None])
        norm += amp
        amp *= 0.5
        p *= 2
        if p > n:
            break
    return total / norm


def shade(h, light=(-0.6, -0.8), strength=1.0):
    """Light a height map from the top left; returns -1..1 (roughly)."""
    gy, gx = np.gradient(np.pad(h, 1, mode="wrap"))
    gx, gy = gx[1:-1, 1:-1], gy[1:-1, 1:-1]
    return np.clip(-(gx * light[0] + gy * light[1]) * strength, -1, 1)


def to_tile(m, spread):
    """-1..1 to a grey tile around 128."""
    return Image.fromarray(np.clip(128 + m * spread, 0, 255).astype(np.uint8), "L")


def leather():
    # pebbled grain: irregular rounded cells (Voronoi of scattered points, with wobbly edges),
    # domed, with fine creases between them and tiny pores on top
    cell = 12.8  # 80 cells across the tile
    k = int(N / cell)
    gy, gx = np.mgrid[0:k, 0:k]
    pts = np.stack([(gx + rng.uniform(0.12, 0.88, (k, k))) * cell, (gy + rng.uniform(0.12, 0.88, (k, k))) * cell], -1).reshape(-1, 2)
    # copies around the tile, so the cells join up across its edges
    big = np.concatenate([pts + [dx, dy] for dx in (-N, 0, N) for dy in (-N, 0, N)])
    yy, xx = np.mgrid[0:N, 0:N].astype(float)
    wx = periodic_noise(N, 64, 3, 21) * 3.0
    wy = periodic_noise(N, 64, 3, 22) * 3.0
    q = np.stack([(xx + wx).ravel() + 0.5, (yy + wy).ravel() + 0.5], -1)
    d, _ = cKDTree(big).query(q, k=2)
    f1, f2 = d[:, 0].reshape(N, N), d[:, 1].reshape(N, N)
    edge = f2 - f1  # 0 on a crease
    dome = np.sqrt(np.clip(edge / 5.0, 0, 1))
    pores = periodic_noise(N, 512, 2, 23)
    h = dome * 2.2 + pores * 0.25 + periodic_noise(N, 128, 3, 24) * 0.3
    lit = shade(h, strength=0.8)
    crease = 1 - np.clip(edge / 1.4, 0, 1)
    m = lit * 0.7 - crease * 0.45 + pores * 0.12 + periodic_noise(N, 16, 4, 4) * 0.05
    to_tile(m, 70).save(os.path.join(OUT, "leather-tile.png"), optimize=True)

    # the colour: warm brown with darker worn patches, no grain
    W, H = 1280, 800
    yy, xx = np.mgrid[0:H, 0:W] / max(W, H)
    base = np.array([108, 58, 30], float)
    patches = periodic_noise(1280, 5, 6, 7)[:H, :W]
    light = 1 + 0.13 * patches - 0.12 * np.clip(-patches * 1.6, 0, 1) ** 2
    # a little darker toward the edges, like a cover handled for years
    cx, cy = xx - 0.5, yy - 0.5 * H / W
    vign = 1 - 0.35 * np.clip(np.hypot(cx * 1.0, cy * 1.5) - 0.25, 0, 1)
    img = base[None, None, :] * (light * vign)[..., None]
    Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(2)).save(os.path.join(OUT, "leather-broad.jpg"), quality=92)


def parchment():
    # the grain of the sheet: soft fine mottling (blurred noise, the same in every direction)
    # and a scatter of short faint fibres, mostly lying one way
    from scipy.ndimage import gaussian_filter
    from PIL import ImageDraw
    r = np.random.default_rng(11)

    def blob(sigma):
        g = gaussian_filter(r.standard_normal((N, N)), sigma, mode="wrap")
        return g / (np.abs(g).max() + 1e-9)

    fine = blob(0.9) * 0.35 + blob(2.5) * 0.4 + blob(8) * 0.5
    fib = Image.new("L", (N, N), 128)
    dr = ImageDraw.Draw(fib)
    for _ in range(2600):
        x, y = r.uniform(0, N, 2)
        ang = r.normal(0.15, 0.5)
        ln = r.uniform(6, 22)
        dx, dy = np.cos(ang) * ln, np.sin(ang) * ln
        shade_v = int(128 + r.choice([-1, 1]) * r.uniform(10, 26))
        for ox in (-N, 0, N):
            for oy in (-N, 0, N):
                dr.line([(x + ox, y + oy), (x + dx + ox, y + dy + oy)], fill=shade_v, width=1)
    fibres = (np.array(fib.filter(ImageFilter.GaussianBlur(0.6)), float) - 128) / 26
    h = fine + fibres * 0.3
    m = shade(gaussian_filter(h, 0.8, mode="wrap"), strength=3) * 0.35 + fine * 0.45 + fibres * 0.35
    to_tile(m, 14).save(os.path.join(OUT, "parchment-tile.png"), optimize=True)

    # the colour: cream with clouds of age, darkened burnt edges and a few foxing spots
    W, H = 1280, 800
    yy, xx = np.mgrid[0:H, 0:W].astype(float)
    base = np.array([236, 220, 186], float)
    clouds = periodic_noise(1280, 5, 6, 13)[:H, :W]
    light = 1 + 0.06 * clouds
    # edges: distance to the nearest edge, with a ragged line
    # (a soft minimum of the distances to the four edges, so the corners are rounded, not mitred)
    ds = np.stack([xx, W - 1 - xx, yy, H - 1 - yy]) / H
    d = -np.log(np.exp(-ds * 30).sum(0)) / 30
    rag = periodic_noise(1280, 24, 4, 14)[:H, :W] * 0.035
    edge = np.clip(1 - (d + rag) / 0.16, 0, 1) ** 1.6
    tint = np.array([0.78, 0.62, 0.42])  # browner toward the edge
    img = base[None, None, :] * light[..., None]
    img = img * (1 - edge[..., None] * (1 - tint[None, None, :]))
    # foxing: small soft brown spots
    r = np.random.default_rng(15)
    for _ in range(26):
        cx, cy, rad = r.uniform(60, W - 60), r.uniform(50, H - 50), r.uniform(1.5, 4.5)
        s = np.exp(-((xx - cx) ** 2 + (yy - cy) ** 2) / (2 * rad * rad))
        img = img * (1 - r.uniform(0.12, 0.3) * s[..., None] * np.array([0.6, 0.85, 1.1])[None, None, :])
    Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.8)).save(os.path.join(OUT, "parchment-broad.jpg"), quality=92)


if __name__ == "__main__":
    leather()
    parchment()
    for f in sorted(os.listdir(OUT)):
        print(f, os.path.getsize(os.path.join(OUT, f)))
