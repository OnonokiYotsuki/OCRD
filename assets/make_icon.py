"""Draws the app icon: a "d" whose bowl holds two lines of text.

    python make_icon.py            writes ocrd.svg, ocrd.ico and ocrd.png next to this file
    python make_icon.py <folder>   writes every size and format into a folder
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageChops

TOP, BOTTOM, WHITE, YELLOW = (76, 139, 255), (98, 72, 232), "#FFFFFF", "#FFD23F"

# Edge length of the picture: margin and corners of the tile, then the ring (left, top, size, thickness), the
# top of the stem, and the lines of text (left, top, width, height). The stem is as thick as the ring and
# ends flush with it. All of it lies on whole pixels, so every small size has numbers of its own.
SHAPES = {
    16: (0, 3.5, (3, 5, 9, 2), 2, [(6, 9, 3, 1)]),
    20: (0, 4.5, (4, 6, 11, 2), 3, [(7, 10, 5, 1), (7, 12, 3, 1)]),
    24: (0, 5, (5, 7, 13, 3), 4, [(9, 12, 5, 1), (9, 14, 3, 1)]),
    32: (1, 7, (8, 10, 16, 3), 6, [(13, 15, 6, 2), (13, 19, 4, 2)]),
    40: (1, 8.5, (10, 13, 20, 4), 7, [(16, 20, 8, 2), (16, 24, 5, 2)]),
    48: (2, 10, (12, 15, 24, 5), 9, [(19, 23, 9, 3), (19, 28, 6, 3)]),
    64: (2, 13.5, (17, 22, 30, 6), 12, [(26, 33, 11, 3), (26, 38, 8, 3)]),
    1024: (32, 216, (272, 352, 480, 96), 192, [(406, 530, 212, 48), (406, 606, 148, 48)]),
}


def masks(size):
    """Tile, letter and lines as transparency."""
    k = size if size in SHAPES else 1024
    margin, corner, (x, y, w, t), top, lines = SHAPES[k]
    fine = 16 if size <= 64 else 8 if size <= 256 else 4
    at = (np.arange(size * fine, dtype=np.float32) + 0.5) * k / (size * fine)

    def box(x, y, w, h, q=0):
        """Which of the fine points lie in a box with round corners."""
        far = lambda a, w: np.maximum(np.abs(at - a - w / 2) - w / 2 + q, 0)
        return far(x, w)[None, :] ** 2 + far(y, h)[:, None] ** 2 <= max(q, 1e-3) ** 2

    def pixels(m):
        share = m.reshape(size, fine, size, fine).mean((1, 3), dtype=np.float32)
        return Image.fromarray((share * 255 + 0.5).astype(np.uint8))

    # Ends are round where there are enough pixels to show it.
    end = 0.5 if size >= 40 else 0
    letter = box(x, y, w, w, w / 2) & ~box(x + t, y + t, w - 2 * t, w - 2 * t, w / 2 - t)
    letter |= box(x + w - t, top, t, y + w - top, t * (end or 0.25))
    text = np.logical_or.reduce([box(*b, b[3] * end) for b in lines])
    return [pixels(m) for m in (box(margin, margin, k - 2 * margin, k - 2 * margin, corner), letter, text)]


def draw(size):
    tile, letter, text = masks(size)
    at = (np.arange(size) + 0.5) / size
    way = ((at[None, :] * 0.35 + at[:, None]) / 1.35)[..., None]
    img = Image.fromarray((np.array(TOP) * (1 - way) + np.array(BOTTOM) * way + 0.5).astype(np.uint8))
    img.paste(WHITE, mask=letter)
    img.paste(YELLOW, mask=text)
    img.putalpha(tile)
    return img


def one_colour(size, colour):
    """Only the sign, without the tile."""
    _, letter, text = masks(size)
    img = Image.new("RGBA", (size, size), colour)
    img.putalpha(ImageChops.lighter(letter, text))
    return img


def svg(tile=True, letter=WHITE, text=YELLOW):
    margin, corner, (x, y, w, t), top, lines = SHAPES[1024]
    wide = 1024 - 2 * margin
    # The end of the gradient is where the line across it goes through the lower right corner.
    end = 1024 * 1.35 / (1 + 0.35**2)
    ground = f"""  <defs><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="{end * 0.35:.1f}" y2="{end:.1f}"><stop offset="0" stop-color="rgb{TOP}"/><stop offset="1" stop-color="rgb{BOTTOM}"/></linearGradient></defs>
  <rect x="{margin}" y="{margin}" width="{wide}" height="{wide}" rx="{corner}" fill="url(#g)"/>
""" if tile else ""
    rows = "".join(f'\n    <rect x="{a}" y="{b}" width="{c}" height="{d}" rx="{d // 2}"/>' for a, b, c, d in lines)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <title>ocrd</title>
{ground}  <circle cx="{x + w // 2}" cy="{y + w // 2}" r="{(w - t) // 2}" fill="none" stroke="{letter}" stroke-width="{t}"/>
  <rect x="{x + w - t}" y="{top}" width="{t}" height="{y + w - top}" rx="{t // 2}" fill="{letter}"/>
  <g fill="{text}">{rows}
  </g>
</svg>
"""


ICO = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def ico(path):
    draw(256).save(path, sizes=[(s, s) for s in ICO], append_images=[draw(s) for s in ICO[:-1]])


def everything(to):
    for s in ICO + [512, 1024]:
        (to / "png").mkdir(parents=True, exist_ok=True)
        draw(s).save(to / "png" / f"ocrd-{s}.png", optimize=True)
    (to / "one-colour").mkdir(exist_ok=True)
    for name, colour in (("white", WHITE), ("black", "#000000")):
        (to / "one-colour" / f"ocrd-{name}.svg").write_text(svg(False, colour, colour), "utf-8", newline="\n")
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
