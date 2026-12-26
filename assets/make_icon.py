"""Draws the app icon: the frame of a selected area with a text cursor in the middle.

    python make_icon.py            writes ocrd.svg, ocrd.ico and ocrd.png next to this file
    python make_icon.py <folder>   writes every size and format into a folder
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageChops

BLUE, WHITE, YELLOW = "#4F63EA", "#FFFFFF", "#FFD23F"

# Everything is centred. Edge length of the picture: margin and corners of the tile, then the frame (size,
# thickness, gap in the middle of each side, corners) and the cursor (width, height, thickness of its feet
# and of its stem). All of it lies on whole pixels, so every small size has numbers of its own.
SHAPES = {
    16: (0, 3.5, (12, 2, 4, 1.4), (6, 6, 1, 2)),
    20: (0, 4.5, (14, 2, 4, 2), (6, 8, 2, 2)),
    24: (0, 5, (16, 2, 6, 2.6), (6, 8, 2, 2)),
    32: (1, 7, (22, 3, 8, 3.8), (8, 12, 2, 2)),
    40: (1, 8.5, (26, 3, 10, 4.5), (10, 14, 3, 4)),
    48: (2, 10, (30, 4, 10, 5.5), (10, 16, 3, 4)),
    64: (2, 13.5, (40, 5, 14, 7), (14, 22, 5, 6)),
    1024: (32, 216, (640, 80, 224, 112), (224, 336, 72, 80)),
}


def masks(size):
    """Tile, frame and cursor as transparency."""
    k = size if size in SHAPES else 1024
    margin, corner, (w, t, gap, q), (cw, ch, foot, stem) = SHAPES[k]
    fine = 16 if size <= 64 else 8 if size <= 256 else 4
    at = (np.arange(size * fine, dtype=np.float32) + 0.5) * k / (size * fine) - k / 2

    def box(w, h, q=0, x=0, y=0):
        """Which of the fine points lie in a box with round corners around a point near the middle."""
        far = lambda a, w: np.maximum(np.abs(at - a) - w / 2 + q, 0)
        return far(x, w)[None, :] ** 2 + far(y, h)[:, None] ** 2 <= max(q, 1e-3) ** 2

    def pixels(m):
        share = m.reshape(size, fine, size, fine).mean((1, 3), dtype=np.float32)
        return Image.fromarray((share * 255 + 0.5).astype(np.uint8))

    # The ends are round where there are enough pixels to show it.
    end = t / 2 if size >= 40 else 0
    frame = box(w, w, q) & ~box(w - 2 * t, w - 2 * t, max(q - t, 0)) & ~box(gap + 2 * end, k) & ~box(k, gap + 2 * end)
    cursor = box(stem, ch - foot)
    for a in (-1, 1):
        cursor |= box(cw, foot, foot / 2 if end else 0, 0, a * (ch - foot) / 2)
        for b in (-1, 1) if end else ():
            for x, y in ((a * (gap / 2 + end), b * (w - t) / 2), (b * (w - t) / 2, a * (gap / 2 + end))):
                frame |= box(t, t, end, x, y)
    return [pixels(m) for m in (box(k - 2 * margin, k - 2 * margin, corner), frame, cursor)]


def draw(size):
    tile, frame, cursor = masks(size)
    img = Image.new("RGB", (size, size), BLUE)
    img.paste(WHITE, mask=frame)
    img.paste(YELLOW, mask=cursor)
    img.putalpha(tile)
    return img


def one_colour(size, colour):
    """Only the sign, without the tile."""
    _, frame, cursor = masks(size)
    img = Image.new("RGBA", (size, size), colour)
    img.putalpha(ImageChops.lighter(frame, cursor))
    return img


def svg(tile=BLUE, frame=WHITE, cursor=YELLOW):
    margin, corner, (w, t, gap, q), (cw, ch, foot, stem) = SHAPES[1024]
    # The lines are drawn along their middle; the round ends reach to the gap.
    a, b, r = 512 - (w - t) // 2, 512 + (w - t) // 2, q - t // 2
    c, d = 512 - gap // 2 - t // 2, 512 + gap // 2 + t // 2
    corners = f"M{a} {c}V{a + r}A{r} {r} 0 0 1 {a + r} {a}H{c}M{d} {a}H{b - r}A{r} {r} 0 0 1 {b} {a + r}V{c}M{b} {d}V{b - r}A{r} {r} 0 0 1 {b - r} {b}H{d}M{c} {b}H{a + r}A{r} {r} 0 0 1 {a} {b - r}V{d}"
    left, top, bottom = 512 - cw // 2, 512 - ch // 2, 512 + ch // 2 - foot
    ground = f'  <rect x="{margin}" y="{margin}" width="{1024 - 2 * margin}" height="{1024 - 2 * margin}" rx="{corner}" fill="{tile}"/>\n' if tile else ""
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <title>ocrd</title>
{ground}  <path fill="none" stroke="{frame}" stroke-width="{t}" stroke-linecap="round" d="{corners}"/>
  <g fill="{cursor}">
    <rect x="{left}" y="{top}" width="{cw}" height="{foot}" rx="{foot // 2}"/>
    <rect x="{512 - stem // 2}" y="{top + foot // 2}" width="{stem}" height="{ch - foot}"/>
    <rect x="{left}" y="{bottom}" width="{cw}" height="{foot}" rx="{foot // 2}"/>
  </g>
</svg>
'''


ICO = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def ico(path):
    draw(256).save(path, sizes=[(s, s) for s in ICO], append_images=[draw(s) for s in ICO[:-1]])


def everything(to):
    for s in ICO + [512, 1024]:
        (to / "png").mkdir(parents=True, exist_ok=True)
        draw(s).save(to / "png" / f"ocrd-{s}.png", optimize=True)
    (to / "one-colour").mkdir(exist_ok=True)
    for name, colour in (("white", WHITE), ("black", "#000000")):
        (to / "one-colour" / f"ocrd-{name}.svg").write_text(svg(None, colour, colour), "utf-8", newline="\n")
        for s in (16, 32, 256):
            one_colour(s, colour).save(to / "one-colour" / f"ocrd-{name}-{s}.png", optimize=True)
    (to / "ocrd.svg").write_text(svg(), "utf-8", newline="\n")
    ico(to / "ocrd.ico")
    big = draw(1024)
    big.save(to / "ocrd.icns", append_images=[draw(s) for s in (16, 32, 64, 128, 256, 512)])
    draw(512).save(to / "ocrd.webp", lossless=True)
    # These two have no transparency.
    flat = Image.new("RGB", (1024, 1024), "white")
    flat.paste(big, mask=big)
    flat.save(to / "ocrd.jpg", quality=95, subsampling=0)
    small = Image.new("RGB", (256, 256), "white")
    small.paste(draw(256), mask=draw(256))
    small.save(to / "ocrd.bmp")


if __name__ == "__main__":
    if len(sys.argv) > 1:
        everything(Path(sys.argv[1]))
    else:
        here = Path(__file__).parent
        ico(here / "ocrd.ico")
        draw(256).save(here / "ocrd.png", optimize=True)
        (here / "ocrd.svg").write_text(svg(), "utf-8", newline="\n")
